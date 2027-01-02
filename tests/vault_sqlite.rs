use keybox::core::model::{self, EntryData, SeedPhraseData, Vault};
use keybox::core::storage::{Database, DbError, Table};
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;

fn temp_db_path(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("keybox_sqlite_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    (dir.clone(), dir.join("keybox.db"))
}

#[test]
fn open_creates_missing_parent_directories() {
    let dir = temp_db_path("nested").0;
    let db_path = dir.join("a").join("b").join("keybox.db");
    let db = Database::open(&db_path).expect("open nested db");
    assert!(db_path.exists());
    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn password_and_seed_phrase_crud() {
    let (dir, db_path) = temp_db_path("crud");
    let db = Database::open(&db_path).expect("open db");
    let key = model::setup_vault(&db, "secret-password").expect("setup");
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
fn metadata_and_row_primitives() {
    let (dir, db_path) = temp_db_path("primitives");
    let db = Database::open(&db_path).expect("open db");

    assert_eq!(db.get_metadata("missing").unwrap(), None);
    db.save_metadata("k", b"v1").unwrap();
    assert_eq!(db.get_metadata("k").unwrap(), Some(b"v1".to_vec()));
    db.save_metadata("k", b"v2").unwrap();
    assert_eq!(db.get_metadata("k").unwrap(), Some(b"v2".to_vec()));

    assert!(db.list_rows(Table::Passwords).unwrap().is_empty());
    assert_eq!(db.get_row(Table::Passwords, 1).unwrap(), None);

    let r1 = db
        .add_row(Table::Passwords, b"d1", b"123456789012")
        .unwrap();
    let r2 = db
        .add_row(Table::Passwords, b"d2", b"123456789012")
        .unwrap();
    let orig = db.get_row(Table::Passwords, r1).unwrap().unwrap();
    assert_eq!(orig.encrypted_data, b"d1");

    db.update_row(Table::Passwords, r1, b"d1_new", b"999999999999")
        .unwrap();
    let mod_row = db.get_row(Table::Passwords, r1).unwrap().unwrap();
    assert_eq!(mod_row.encrypted_data, b"d1_new");
    assert_eq!(mod_row.nonce, b"999999999999");
    assert_eq!(mod_row.created_at, orig.created_at);

    db.delete_row(Table::Passwords, 9999).unwrap();
    db.delete_row(Table::Passwords, r1).unwrap();
    assert_eq!(db.get_row(Table::Passwords, r1).unwrap(), None);
    assert!(db.get_row(Table::Passwords, r2).unwrap().is_some());

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn with_transaction_commits_on_ok_and_rolls_back_on_err() {
    let (dir, db_path) = temp_db_path("tx");
    let db = Database::open(&db_path).expect("open db");

    db.with_transaction(|| {
        db.save_metadata("committed", b"yes")?;
        Ok::<(), DbError>(())
    })
    .expect("commit tx");
    assert_eq!(db.get_metadata("committed").unwrap(), Some(b"yes".to_vec()));

    let res: Result<(), DbError> = db.with_transaction(|| {
        db.save_metadata("rolled_back", b"nope")?;
        Err(DbError::InvalidReorder)
    });
    assert!(matches!(res, Err(DbError::InvalidReorder)));
    assert_eq!(db.get_metadata("rolled_back").unwrap(), None);

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn reorder_rows_and_invalid_reorder_on_both_tables() {
    let (dir, db_path) = temp_db_path("reorder");
    let mut db = Database::open(&db_path).expect("open db");

    // Empty table reorder succeeds.
    db.reorder_rows(Table::Passwords, &[])
        .expect("empty reorder");

    let a = db.add_row(Table::Passwords, b"a", b"123456789012").unwrap();
    let b = db.add_row(Table::Passwords, b"b", b"123456789012").unwrap();
    let c = db.add_row(Table::Passwords, b"c", b"123456789012").unwrap();

    db.reorder_rows(Table::Passwords, &[c, a, b])
        .expect("reorder passwords");
    let ids: Vec<i64> = db
        .list_rows(Table::Passwords)
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(ids, vec![c, a, b]);

    for bad in [
        &[a, b][..],
        &[a, a, c][..],
        &[a, b, 999][..],
        &[a, b, c, 999][..],
    ] {
        assert!(matches!(
            db.reorder_rows(Table::Passwords, bad),
            Err(DbError::InvalidReorder)
        ));
    }

    let p1 = db
        .add_row(Table::SeedPhrases, b"p1", b"123456789012")
        .unwrap();
    let p2 = db
        .add_row(Table::SeedPhrases, b"p2", b"123456789012")
        .unwrap();
    db.reorder_rows(Table::SeedPhrases, &[p2, p1])
        .expect("reorder phrases");
    let pids: Vec<i64> = db
        .list_rows(Table::SeedPhrases)
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .collect();
    assert_eq!(pids, vec![p2, p1]);

    drop(db);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validate_existing_db_and_checkpoint() {
    let (dir, db_path) = temp_db_path("validate");
    let db = Database::open(&db_path).expect("open db");
    db.checkpoint().expect("checkpoint clean db");
    drop(db);

    Database::validate_existing_db(&db_path).expect("valid keybox db");
    assert!(matches!(
        Database::validate_existing_db(&dir.join("missing.db")),
        Err(DbError::Corrupt(_))
    ));
    assert!(matches!(
        Database::validate_existing_db(&dir),
        Err(DbError::Corrupt(_))
    ));

    let foreign = dir.join("foreign.db");
    let conn = Connection::open(&foreign).expect("create foreign sqlite");
    conn.execute_batch("CREATE TABLE unrelated (id INTEGER PRIMARY KEY);")
        .expect("create unrelated table");
    drop(conn);
    assert!(matches!(
        Database::validate_existing_db(&foreign),
        Err(DbError::Corrupt(_))
    ));

    let junk = dir.join("junk.db");
    fs::write(&junk, b"this is not a sqlite database").expect("write junk");
    assert!(matches!(
        Database::validate_existing_db(&junk),
        Err(DbError::Corrupt(_))
    ));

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
fn db_error_display_messages_are_non_empty() {
    assert!(!DbError::Corrupt("bad").to_string().is_empty());
    assert!(!DbError::InvalidReorder.to_string().is_empty());
    assert!(
        !DbError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "gone"))
            .to_string()
            .is_empty()
    );
}
