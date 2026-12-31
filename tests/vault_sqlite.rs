use keybox_rs::core::model::{self, EntryData, SeedPhraseData, Vault};
use keybox_rs::core::storage::{Database, DbError, Table};
use std::fs;
use std::path::PathBuf;

fn temp_db_path(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("keybox_sqlite_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    (dir.clone(), dir.join("keybox.db"))
}

#[test]
fn password_and_seed_phrase_crud() {
    let (dir, db_path) = temp_db_path("crud");
    let db = Database::open(&db_path).expect("open db");
    let key = model::setup_vault(&db, "secret").expect("setup");
    let vault = Vault::new(&db, key);

    let id = vault
        .add_entry(&EntryData {
            website: "Gmail".into(),
            username: "user@gmail.com".into(),
            password: "pw1".into(),
            profile: "Default".into(),
            icon: None,
            color: Some("#6366f1".into()),
        })
        .expect("add entry");
    assert_eq!(vault.list_entries().unwrap().len(), 1);
    assert_eq!(vault.get_entry(id).unwrap().password, "pw1");

    vault
        .update_entry(
            id,
            &EntryData {
                website: "Gmail".into(),
                username: "user@gmail.com".into(),
                password: "pw2".into(),
                profile: "Work".into(),
                icon: None,
                color: None,
            },
        )
        .expect("update entry");
    let updated = vault.get_entry(id).unwrap();
    assert_eq!(updated.password, "pw2");
    assert_eq!(updated.profile, "Work");

    vault.delete_entry(id).expect("delete entry");
    assert!(vault.list_entries().unwrap().is_empty());

    let pid = vault
        .add_seed_phrase(&SeedPhraseData {
            name: "Cold Wallet".into(),
            phrase: "alpha beta gamma".into(),
            profile: "Finance".into(),
        })
        .expect("add phrase");
    assert_eq!(vault.list_seed_phrases().unwrap().len(), 1);
    assert_eq!(
        vault.get_seed_phrase(pid).unwrap().phrase,
        "alpha beta gamma"
    );

    vault
        .update_seed_phrase(
            pid,
            &SeedPhraseData {
                name: "Cold Wallet 2".into(),
                phrase: "delta epsilon zeta".into(),
                profile: "Finance".into(),
            },
        )
        .expect("update phrase");
    assert_eq!(
        vault.get_seed_phrase(pid).unwrap().phrase,
        "delta epsilon zeta"
    );

    vault.delete_seed_phrase(pid).expect("delete phrase");
    assert!(vault.list_seed_phrases().unwrap().is_empty());

    drop(vault);
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reorder_rows_and_invalid_reorder() {
    let (dir, db_path) = temp_db_path("reorder");
    let mut db = Database::open(&db_path).expect("open db");
    let a = db.add_row(Table::Passwords, b"a", b"123456789012").unwrap();
    let b = db.add_row(Table::Passwords, b"b", b"123456789012").unwrap();
    let c = db.add_row(Table::Passwords, b"c", b"123456789012").unwrap();

    db.reorder_rows(Table::Passwords, &[c, a, b])
        .expect("reorder");
    let ids: Vec<i64> = db
        .list_rows(Table::Passwords)
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, vec![c, a, b]);

    assert!(matches!(
        db.reorder_rows(Table::Passwords, &[a, b]),
        Err(DbError::InvalidReorder)
    ));

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn corrupted_database_fails_integrity_check() {
    let (dir, db_path) = temp_db_path("corrupt");
    fs::write(&db_path, b"this is not a sqlite database").expect("write junk");

    assert!(matches!(Database::open(&db_path), Err(DbError::Corrupt(_))));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn settings_table_saves_and_overwrites() {
    let (dir, db_path) = temp_db_path("settings");
    let db = Database::open(&db_path).expect("open db");

    assert_eq!(db.get_setting("auto_lock").unwrap(), None);

    db.save_setting("auto_lock", "15 minutes")
        .expect("save setting");
    assert_eq!(
        db.get_setting("auto_lock").unwrap().as_deref(),
        Some("15 minutes")
    );

    db.save_setting("auto_lock", "Never")
        .expect("overwrite setting");
    assert_eq!(
        db.get_setting("auto_lock").unwrap().as_deref(),
        Some("Never")
    );

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}
