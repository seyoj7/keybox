use keybox_rs::core::model::{self, EntryData, SeedPhraseData, Vault, VaultError};
use keybox_rs::core::storage::Database;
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
