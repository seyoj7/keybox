use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::core::storage::{DbError, set_owner_only_permissions};

const UI_STATE_FILE_NAME: &str = "ui.json";
const CONFIG_DIR_NAME: &str = "keybox";
const CONFIG_FILE_NAME: &str = "config.json";

pub const DEFAULT_DB_PATH: &str = "keybox.db";
pub const DEFAULT_AUTO_LOCK: &str = "5 minutes";
pub const DEFAULT_THEME: &str = "System";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub auto_lock: String,
    pub db_path: String,
    pub theme: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_lock: DEFAULT_AUTO_LOCK.to_owned(),
            db_path: default_db_path().to_string_lossy().into_owned(),
            theme: DEFAULT_THEME.to_owned(),
        }
    }
}

pub fn app_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| {
        std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData").join("Roaming"))
    });

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|p| PathBuf::from(p).join("Library").join("Application Support"));

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")));

    base.map(|dir| dir.join(CONFIG_DIR_NAME))
}

fn app_file_path(file_name: &str) -> PathBuf {
    match app_data_dir() {
        Some(dir) => dir.join(file_name),
        None => PathBuf::from(file_name),
    }
}

pub fn config_path() -> PathBuf {
    app_file_path(CONFIG_FILE_NAME)
}

pub fn ui_state_path() -> PathBuf {
    app_file_path(UI_STATE_FILE_NAME)
}

pub fn default_db_path() -> PathBuf {
    app_file_path(DEFAULT_DB_PATH)
}

pub fn load_config_from(path: &Path) -> Result<AppConfig, DbError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AppConfig::default());
        }
        Err(err) => return Err(err.into()),
    };
    serde_json::from_str(&content)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err).into())
}

pub fn save_config_to(path: &Path, config: &AppConfig) -> Result<(), DbError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    fs::write(path, json)?;
    set_owner_only_permissions(path)?;
    Ok(())
}

pub fn load_config() -> Result<AppConfig, DbError> {
    load_config_from(&config_path())
}

pub fn save_config(config: &AppConfig) -> Result<(), DbError> {
    save_config_to(&config_path(), config)
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct UiState {
    pub window_width: f32,
    pub window_height: f32,
    #[serde(default)]
    pub window_x: Option<f32>,
    #[serde(default)]
    pub window_y: Option<f32>,
    pub sidebar_width: f32,
}

pub fn load_ui_state() -> Option<UiState> {
    let content = fs::read_to_string(ui_state_path()).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_ui_state(state: &UiState) {
    let path = ui_state_path();
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, json);
    }
}
