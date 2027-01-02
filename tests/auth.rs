use keybox::core::crypto;
use keybox::core::model::{self, DEFAULT_PROFILE, EntryData, SeedPhraseData, Vault, VaultError};
use keybox::core::storage::{Database, Table};
use std::fs;
use std::path::PathBuf;

fn temp_db_path(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("keybox_auth_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    (dir.clone(), dir.join("keybox.db"))
}

#[test]
fn setup_unlock_and_wrong_password() {
    let (dir, db_path) = temp_db_path("setup_unlock");
    let db = Database::open(&db_path).expect("open db");

    assert!(!model::is_vault_initialized(&db).expect("check init"));
    assert!(matches!(
        model::unlock_vault(&db, "pw"),
        Err(VaultError::NotInitialized)
    ));

    let key = model::setup_vault(&db, "correct-password").expect("setup vault");
    assert!(model::is_vault_initialized(&db).expect("check init"));
    assert!(matches!(
        model::setup_vault(&db, "other-password"),
        Err(VaultError::AlreadyInitialized)
    ));

    let unlocked = model::unlock_vault(&db, "correct-password").expect("unlock");
    assert_eq!(*key, *unlocked);
    assert!(matches!(
        model::unlock_vault(&db, "wrong-password"),
        Err(VaultError::InvalidPassword)
    ));

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn unlock_fails_when_verification_metadata_incomplete_or_tampered() {
    let (dir, db_path) = temp_db_path("bad_meta");
    let db = Database::open(&db_path).expect("open db");

    db.save_metadata("master_salt", &[1u8; 16]).expect("salt");
    assert!(matches!(
        model::unlock_vault(&db, "correct-password"),
        Err(VaultError::NotInitialized)
    ));

    db.save_metadata("verification_nonce", &[2u8; 12])
        .expect("nonce");
    assert!(matches!(
        model::unlock_vault(&db, "correct-password"),
        Err(VaultError::NotInitialized)
    ));

    db.save_metadata("verification_token", &[3u8; 32])
        .expect("token");
    assert!(matches!(
        model::unlock_vault(&db, "correct-password"),
        Err(VaultError::InvalidPassword)
    ));

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn change_master_password_reencrypts_all_data() {
    let (dir, db_path) = temp_db_path("change_pw");
    let db = Database::open(&db_path).expect("open db");

    let key = model::setup_vault(&db, "old-password").expect("setup vault");
    let vault = Vault::new(&db, key);
    let entry_id = vault
        .add_entry(&EntryData {
            website: "GitHub".into(),
            username: "alice".into(),
            password: "entry-secret".into(),
            profile: DEFAULT_PROFILE.into(),
            icon: None,
            color: None,
        })
        .expect("add entry");
    let phrase_id = vault
        .add_seed_phrase(&SeedPhraseData {
            name: "Main Wallet".into(),
            phrase: "one two three four".into(),
            profile: DEFAULT_PROFILE.into(),
        })
        .expect("add seed phrase");
    drop(vault);

    let new_key = model::change_master_password(&db, "old-password", "new-password")
        .expect("change password");
    assert!(matches!(
        model::unlock_vault(&db, "old-password"),
        Err(VaultError::InvalidPassword)
    ));

    let reopened = Vault::new(&db, new_key.clone());
    assert_eq!(
        reopened.get_entry(entry_id).unwrap().password,
        "entry-secret"
    );
    assert_eq!(
        reopened.get_seed_phrase(phrase_id).unwrap().phrase,
        "one two three four"
    );
    assert_eq!(*reopened.into_key(), *new_key);

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn change_master_password_rejects_uninitialized_and_wrong_old_password() {
    let (dir, db_path) = temp_db_path("change_pw_errors");
    let db = Database::open(&db_path).expect("open db");

    assert!(matches!(
        model::change_master_password(&db, "old-password", "new-password"),
        Err(VaultError::NotInitialized)
    ));

    let key = model::setup_vault(&db, "old-password").expect("setup");
    let vault = Vault::new(&db, key);
    let entry_id = vault
        .add_entry(&EntryData {
            website: "Site".into(),
            username: "bob".into(),
            password: "pw".into(),
            profile: DEFAULT_PROFILE.into(),
            icon: None,
            color: None,
        })
        .expect("add entry");
    drop(vault);

    assert!(matches!(
        model::change_master_password(&db, "wrong-old-pw", "new-password"),
        Err(VaultError::InvalidPassword)
    ));

    let reopened_key = model::unlock_vault(&db, "old-password").expect("old password still works");
    let vault = Vault::new(&db, reopened_key);
    assert_eq!(vault.get_entry(entry_id).unwrap().password, "pw");

    drop(vault);
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_row_blocks_password_change_and_fails_listing() {
    let (dir, db_path) = temp_db_path("corrupt_row");
    let db = Database::open(&db_path).expect("open db");

    let key = model::setup_vault(&db, "old-password").expect("setup vault");
    let vault = Vault::new(&db, key.clone());
    let entry_id = vault
        .add_entry(&EntryData {
            website: "GitHub".into(),
            username: "alice".into(),
            password: "entry-secret".into(),
            profile: DEFAULT_PROFILE.into(),
            icon: None,
            color: None,
        })
        .expect("add entry");
    let phrase_id = vault
        .add_seed_phrase(&SeedPhraseData {
            name: "Main Wallet".into(),
            phrase: "one two three four".into(),
            profile: DEFAULT_PROFILE.into(),
        })
        .expect("add seed phrase");
    drop(vault);

    // Corrupt the password row ciphertext.
    let mut row = db.get_row(Table::Passwords, entry_id).unwrap().unwrap();
    row.encrypted_data[0] ^= 0xff;
    db.update_row(Table::Passwords, entry_id, &row.encrypted_data, &row.nonce)
        .expect("corrupt entry row");

    let vault = Vault::new(&db, key.clone());
    let err = vault.list_entries().unwrap_err();
    assert!(matches!(
        err,
        VaultError::CorruptRow {
            table: "passwords",
            id,
            ..
        } if id == entry_id
    ));
    assert!(vault.get_entry(entry_id).is_err());
    drop(vault);

    let err = model::change_master_password(&db, "old-password", "new-password").unwrap_err();
    assert!(matches!(
        err,
        VaultError::CorruptRow {
            table: "passwords",
            id,
            ..
        } if id == entry_id
    ));
    assert!(err.to_string().contains("passwords"));
    assert!(err.to_string().contains(&entry_id.to_string()));
    assert!(model::unlock_vault(&db, "old-password").is_ok());

    // Restore the password row and corrupt the seed phrase row instead.
    row.encrypted_data[0] ^= 0xff;
    db.update_row(Table::Passwords, entry_id, &row.encrypted_data, &row.nonce)
        .expect("restore entry row");
    let mut prow = db.get_row(Table::SeedPhrases, phrase_id).unwrap().unwrap();
    prow.encrypted_data[0] ^= 0xff;
    db.update_row(
        Table::SeedPhrases,
        phrase_id,
        &prow.encrypted_data,
        &prow.nonce,
    )
    .expect("corrupt phrase row");

    let vault = Vault::new(&db, key);
    let err = vault.list_seed_phrases().unwrap_err();
    assert!(matches!(
        err,
        VaultError::CorruptRow {
            table: "seed_phrases",
            id,
            ..
        } if id == phrase_id
    ));
    assert!(vault.get_seed_phrase(phrase_id).is_err());
    drop(vault);

    let err = model::change_master_password(&db, "old-password", "new-password").unwrap_err();
    assert!(matches!(
        err,
        VaultError::CorruptRow {
            table: "seed_phrases",
            id,
            ..
        } if id == phrase_id
    ));
    assert!(err.to_string().contains("seed_phrases"));
    assert!(err.to_string().contains(&phrase_id.to_string()));
    assert!(model::unlock_vault(&db, "old-password").is_ok());

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn valid_ciphertext_with_invalid_json_reports_serialization_error() {
    let (dir, db_path) = temp_db_path("bad_json_row");
    let db = Database::open(&db_path).expect("open db");

    let key = model::setup_vault(&db, "old-password").expect("setup");
    let (ct, nonce) = crypto::encrypt(&key, b"{not json").expect("encrypt bad json");
    let eid = db
        .add_row(Table::Passwords, &ct, &nonce)
        .expect("add entry");
    let pid = db
        .add_row(Table::SeedPhrases, &ct, &nonce)
        .expect("add phrase");

    let vault = Vault::new(&db, key);
    assert!(matches!(
        vault.get_entry(eid),
        Err(VaultError::Serialization)
    ));
    assert!(matches!(
        vault.get_seed_phrase(pid),
        Err(VaultError::Serialization)
    ));
    assert!(matches!(
        vault.list_entries(),
        Err(VaultError::CorruptRow {
            table: "passwords",
            ..
        })
    ));
    assert!(matches!(
        vault.list_seed_phrases(),
        Err(VaultError::CorruptRow {
            table: "seed_phrases",
            ..
        })
    ));

    drop(vault);
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn vault_not_found_for_get_and_update() {
    let (dir, db_path) = temp_db_path("not_found");
    let db = Database::open(&db_path).expect("open db");
    let key = model::setup_vault(&db, "secret-password").expect("setup");
    let vault = Vault::new(&db, key);

    let entry_data = EntryData {
        website: "Ex".into(),
        username: "u".into(),
        password: "p".into(),
        profile: DEFAULT_PROFILE.into(),
        icon: None,
        color: None,
    };
    let phrase_data = SeedPhraseData {
        name: "W".into(),
        phrase: "a b c".into(),
        profile: DEFAULT_PROFILE.into(),
    };

    assert!(matches!(
        vault.get_entry(999),
        Err(VaultError::NotFound(999))
    ));
    assert!(matches!(
        vault.update_entry(999, &entry_data),
        Err(VaultError::NotFound(999))
    ));
    assert!(matches!(
        vault.get_seed_phrase(888),
        Err(VaultError::NotFound(888))
    ));
    assert!(matches!(
        vault.update_seed_phrase(888, &phrase_data),
        Err(VaultError::NotFound(888))
    ));

    drop(vault);
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn setup_vault_refuses_when_data_rows_exist_without_metadata() {
    let (dir, db_path) = temp_db_path("setup_nonempty");
    let db = Database::open(&db_path).expect("open db");
    db.add_row(Table::Passwords, b"cipher", b"123456789012")
        .expect("insert password row");
    assert!(matches!(
        model::setup_vault(&db, "valid-password"),
        Err(VaultError::AlreadyInitialized)
    ));
    drop(db);
    let _ = fs::remove_dir_all(&dir);

    let (dir, db_path) = temp_db_path("setup_nonempty_phrases");
    let db = Database::open(&db_path).expect("open db");
    db.add_row(Table::SeedPhrases, b"cipher", b"123456789012")
        .expect("insert seed phrase row");
    assert!(matches!(
        model::setup_vault(&db, "valid-password"),
        Err(VaultError::AlreadyInitialized)
    ));
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn master_password_min_length_enforced_by_char_count() {
    let (dir, db_path) = temp_db_path("min_len");
    let db = Database::open(&db_path).expect("open db");

    assert!(matches!(
        model::setup_vault(&db, "short-11-ch"),
        Err(VaultError::WeakPassword)
    ));
    // 6 multi-byte chars (< 12 chars even though > 12 bytes).
    assert!(matches!(
        model::setup_vault(&db, "éééééé"),
        Err(VaultError::WeakPassword)
    ));
    assert!(!model::is_vault_initialized(&db).expect("check init"));

    let _key = model::setup_vault(&db, "valid-12-chr").expect("setup with 12 chars");
    assert!(matches!(
        model::change_master_password(&db, "valid-12-chr", "short-11-ch"),
        Err(VaultError::WeakPassword)
    ));
    assert!(model::unlock_vault(&db, "valid-12-chr").is_ok());

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn profile_metadata_helpers_and_existence_checks() {
    let (dir, db_path) = temp_db_path("profiles");
    let db = Database::open(&db_path).expect("open db");

    assert!(model::load_profiles(&db).is_empty());

    let profiles = vec!["Default".to_owned(), "Work".to_owned(), "Crypto".to_owned()];
    model::save_profiles(&db, &profiles);
    assert_eq!(model::load_profiles(&db), profiles);

    assert!(model::profile_exists(&profiles, "default"));
    assert!(model::profile_exists(&[], "DEFAULT"));
    assert!(model::profile_exists(&profiles, "WORK"));
    assert!(!model::profile_exists(&profiles, "Personal"));

    model::save_profiles(&db, &["Personal".to_owned()]);
    assert_eq!(model::load_profiles(&db), vec!["Personal".to_owned()]);

    db.save_metadata("profiles", b"not json")
        .expect("write bad profiles json");
    assert!(model::load_profiles(&db).is_empty());

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn entry_and_phrase_json_defaults() {
    let entry: EntryData =
        serde_json::from_str(r#"{"website":"A","username":"u","password":"p"}"#).unwrap();
    assert_eq!(entry.profile, DEFAULT_PROFILE);
    assert_eq!(entry.icon, None);
    assert_eq!(entry.color, None);

    let phrase: SeedPhraseData = serde_json::from_str(r#"{"name":"W","phrase":"x y"}"#).unwrap();
    assert_eq!(phrase.profile, DEFAULT_PROFILE);
}

#[test]
fn vault_error_display_messages_are_informative() {
    let errs = [
        VaultError::InvalidPassword,
        VaultError::WeakPassword,
        VaultError::NotInitialized,
        VaultError::AlreadyInitialized,
        VaultError::NotFound(42),
        VaultError::Serialization,
        VaultError::Crypto(crypto::CryptoError::DecryptFailed),
        VaultError::CorruptRow {
            table: "passwords",
            id: 7,
            source: Box::new(VaultError::Serialization),
        },
    ];
    for err in errs {
        assert!(!err.to_string().is_empty());
    }
    assert!(VaultError::NotFound(42).to_string().contains("42"));
    assert!(
        VaultError::WeakPassword
            .to_string()
            .contains(&model::MIN_MASTER_PASSWORD_LEN.to_string())
    );
}
