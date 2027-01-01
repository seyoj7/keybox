use keybox_rs::core::storage::{self, AppConfig, DEFAULT_AUTO_LOCK, Database};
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
    let cfg = storage::load_config_from(&missing).expect("missing config uses defaults");
    assert_eq!(cfg.auto_lock, DEFAULT_AUTO_LOCK);
    assert_eq!(
        cfg.db_path,
        storage::default_db_path().to_string_lossy().as_ref()
    );

    let broken = dir.join("broken.json");
    fs::write(&broken, b"{ not valid json").expect("write broken json");
    assert!(storage::load_config_from(&broken).is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_roundtrips_all_settings() {
    let dir = temp_dir("roundtrip");
    let path = dir.join("nested").join("config.json");
    let original = AppConfig {
        auto_lock: "15 minutes".to_owned(),
        db_path: r"D:\Vaults\keybox.db".to_owned(),
        theme: "Light".to_owned(),
    };

    storage::save_config_to(&path, &original).expect("save config");
    let loaded = storage::load_config_from(&path).expect("load config");
    assert_eq!(loaded, original);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn config_path_points_to_os_config_dir() {
    let path = storage::config_path();
    assert_eq!(
        path.file_name().and_then(|n| n.to_str()),
        Some("config.json")
    );
    assert!(path.to_string_lossy().contains("keybox"));
}

#[test]
fn resolve_target_db_path_handles_dir_and_file() {
    assert_eq!(
        storage::resolve_target_db_path(r"D:\SecureData\Keybox"),
        PathBuf::from(r"D:\SecureData\Keybox").join("keybox.db")
    );
    assert_eq!(
        storage::resolve_target_db_path(r"D:\SecureData\custom.db"),
        PathBuf::from(r"D:\SecureData\custom.db")
    );
}

#[test]
fn copy_and_verify_db_copies_valid_sqlite() {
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
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn remove_db_files_deletes_db_wal_and_shm() {
    let dir = temp_dir("remove_old");
    let db_path = dir.join("keybox.db");
    let wal_path = dir.join("keybox.db-wal");
    let shm_path = dir.join("keybox.db-shm");
    fs::write(&db_path, b"db").expect("write db");
    fs::write(&wal_path, b"wal").expect("write wal");
    fs::write(&shm_path, b"shm").expect("write shm");

    let warnings = storage::remove_db_files(&db_path);
    assert!(warnings.is_empty());
    assert!(!db_path.exists());
    assert!(!wal_path.exists());
    assert!(!shm_path.exists());

    let _ = fs::remove_dir_all(&dir);
}
