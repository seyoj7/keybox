use keybox::core::config::{self, AppConfig, DEFAULT_AUTO_LOCK, DEFAULT_THEME};
use keybox::core::storage::{self, Database, DbError};
use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("keybox_config_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn config_uses_defaults_when_missing_and_errors_when_broken() {
    let dir = temp_dir("defaults");
    let missing = dir.join("missing.json");
    let cfg = config::load_config_from(&missing).expect("missing config uses defaults");
    assert_eq!(cfg.auto_lock, DEFAULT_AUTO_LOCK);
    assert_eq!(cfg.theme, DEFAULT_THEME);
    assert_eq!(
        cfg.db_path,
        config::default_db_path().to_string_lossy().as_ref()
    );

    let broken = dir.join("broken.json");
    fs::write(&broken, b"{ not valid json").expect("write broken json");
    assert!(config::load_config_from(&broken).is_err());

    let empty = dir.join("empty.json");
    fs::write(&empty, b"").expect("write empty json");
    assert!(config::load_config_from(&empty).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_partial_json_fills_missing_fields_with_defaults() {
    let dir = temp_dir("partial");
    let path = dir.join("partial.json");
    fs::write(&path, r#"{"theme": "Dark"}"#).expect("write partial json");

    let loaded = config::load_config_from(&path).expect("load partial config");
    assert_eq!(loaded.theme, "Dark");
    assert_eq!(loaded.auto_lock, DEFAULT_AUTO_LOCK);
    assert_eq!(
        loaded.db_path,
        config::default_db_path().to_string_lossy().as_ref()
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_roundtrips_and_overwrites_all_settings() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("nested").join("config.json");
    let original = AppConfig {
        auto_lock: "15 minutes".to_owned(),
        db_path: r"D:\Vaults\keybox.db".to_owned(),
        theme: "Light".to_owned(),
    };

    config::save_config_to(&path, &original).expect("save config");
    assert_eq!(config::load_config_from(&path).expect("load"), original);

    let updated = AppConfig {
        auto_lock: "Never".to_owned(),
        db_path: r"D:\Other\vault.db".to_owned(),
        theme: "Dark".to_owned(),
    };
    config::save_config_to(&path, &updated).expect("overwrite config");
    assert_eq!(config::load_config_from(&path).expect("reload"), updated);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_and_app_paths_point_to_expected_names() {
    let data_dir = config::app_data_dir().expect("app_data_dir should resolve");
    assert_eq!(
        data_dir.file_name().and_then(|n| n.to_str()),
        Some("keybox")
    );

    let cfg_path = config::config_path();
    assert_eq!(
        cfg_path.file_name().and_then(|n| n.to_str()),
        Some("config.json")
    );
    assert!(cfg_path.to_string_lossy().contains("keybox"));

    let ui_path = config::ui_state_path();
    assert_eq!(
        ui_path.file_name().and_then(|n| n.to_str()),
        Some("ui.json")
    );
    assert!(ui_path.to_string_lossy().contains("keybox"));

    let db_path = config::default_db_path();
    assert_eq!(
        db_path.file_name().and_then(|n| n.to_str()),
        Some("keybox.db")
    );
    assert!(db_path.to_string_lossy().contains("keybox"));
}

#[test]
fn resolve_target_db_path_handles_dir_file_whitespace_and_case() {
    assert_eq!(
        storage::resolve_target_db_path(r"D:\SecureData\Keybox"),
        PathBuf::from(r"D:\SecureData\Keybox").join("keybox.db")
    );
    assert_eq!(
        storage::resolve_target_db_path(r"  D:\SecureData\Keybox  "),
        PathBuf::from(r"D:\SecureData\Keybox").join("keybox.db")
    );
    assert_eq!(
        storage::resolve_target_db_path(r"D:\SecureData\custom.db"),
        PathBuf::from(r"D:\SecureData\custom.db")
    );
    assert_eq!(
        storage::resolve_target_db_path(r"D:\SecureData\CUSTOM.DB"),
        PathBuf::from(r"D:\SecureData\CUSTOM.DB")
    );
}

#[test]
fn copy_and_verify_db_copies_valid_sqlite_and_rejects_bad_sources() {
    let dir = temp_dir("copy");
    let src = dir.join("keybox.db");
    let dst = dir.join("moved").join("keybox.db");
    let db = Database::open(&src).expect("create src db");
    db.save_metadata("k", b"value").expect("write metadata");
    drop(db);

    storage::copy_and_verify_db(&src, &dst).expect("copy and verify");
    let reopened = Database::open(&dst).expect("open dst db");
    assert_eq!(reopened.get_metadata("k").unwrap(), Some(b"value".to_vec()));
    drop(reopened);

    let missing = dir.join("does_not_exist.db");
    assert!(storage::copy_and_verify_db(&missing, &dir.join("out1.db")).is_err());

    let corrupt = dir.join("corrupt.db");
    fs::write(&corrupt, b"not sqlite").expect("write corrupt");
    assert!(matches!(
        storage::copy_and_verify_db(&corrupt, &dir.join("out2.db")),
        Err(DbError::Corrupt(_))
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn remove_db_files_deletes_existing_and_ignores_missing() {
    let dir = temp_dir("remove_old");
    let db_path = dir.join("keybox.db");
    let wal_path = dir.join("keybox.db-wal");
    let shm_path = dir.join("keybox.db-shm");

    assert!(storage::remove_db_files(&db_path).is_empty());

    fs::write(&db_path, b"db").expect("write db");
    fs::write(&wal_path, b"wal").expect("write wal");
    fs::write(&shm_path, b"shm").expect("write shm");

    let warnings = storage::remove_db_files(&db_path);
    assert!(warnings.is_empty());
    assert!(!db_path.exists());
    assert!(!wal_path.exists());
    assert!(!shm_path.exists());

    fs::write(&wal_path, b"wal").expect("write wal only");
    assert!(storage::remove_db_files(&db_path).is_empty());
    assert!(!wal_path.exists());

    let _ = fs::remove_dir_all(&dir);
}
