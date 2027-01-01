use keybox_rs::core::model::{self, EntryData, SeedPhraseData, Vault, VaultError};
use keybox_rs::core::storage::{Database, Table};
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

    let _key = model::setup_vault(&db, "correct-password").expect("setup vault");
    assert!(model::is_vault_initialized(&db).expect("check init"));
    assert!(matches!(
        model::setup_vault(&db, "other"),
        Err(VaultError::AlreadyInitialized)
    ));

    assert!(model::unlock_vault(&db, "correct-password").is_ok());
    assert!(matches!(
        model::unlock_vault(&db, "wrong-password"),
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
            profile: "Default".into(),
            icon: None,
            color: None,
        })
        .expect("add entry");
    let phrase_id = vault
        .add_seed_phrase(&SeedPhraseData {
            name: "Main Wallet".into(),
            phrase: "one two three four".into(),
            profile: "Default".into(),
        })
        .expect("add seed phrase");
    drop(vault);

    let new_key = model::change_master_password(&db, "old-password", "new-password")
        .expect("change password");
    assert!(matches!(
        model::unlock_vault(&db, "old-password"),
        Err(VaultError::InvalidPassword)
    ));

    let reopened = Vault::new(&db, new_key);
    assert_eq!(
        reopened.get_entry(entry_id).unwrap().password,
        "entry-secret"
    );
    assert_eq!(
        reopened.get_seed_phrase(phrase_id).unwrap().phrase,
        "one two three four"
    );

    drop(reopened);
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
            profile: "Default".into(),
            icon: None,
            color: None,
        })
        .expect("add entry");
    let phrase_id = vault
        .add_seed_phrase(&SeedPhraseData {
            name: "Main Wallet".into(),
            phrase: "one two three four".into(),
            profile: "Default".into(),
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
fn setup_vault_refuses_when_data_rows_exist_without_metadata() {
    let (dir, db_path) = temp_db_path("setup_nonempty");
    let db = Database::open(&db_path).expect("open db");
    db.add_row(Table::Passwords, b"cipher", b"123456789012")
        .expect("insert password row");
    assert!(matches!(
        model::setup_vault(&db, "pw"),
        Err(VaultError::AlreadyInitialized)
    ));
    drop(db);
    let _ = fs::remove_dir_all(&dir);

    let (dir, db_path) = temp_db_path("setup_nonempty_phrases");
    let db = Database::open(&db_path).expect("open db");
    db.add_row(Table::SeedPhrases, b"cipher", b"123456789012")
        .expect("insert seed phrase row");
    assert!(matches!(
        model::setup_vault(&db, "pw"),
        Err(VaultError::AlreadyInitialized)
    ));
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn master_password_min_length_enforced_on_setup_and_change() {
    let (dir, db_path) = temp_db_path("min_len");
    let db = Database::open(&db_path).expect("open db");

    assert!(matches!(
        model::setup_vault(&db, "short-11-ch"),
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
