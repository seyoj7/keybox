use serde::{Deserialize, Serialize};
use std::fs;

const UI_STATE_PATH: &str = "ui.json";

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct UiState {
    pub window_width: f32,
    pub window_height: f32,
    pub sidebar_width: f32,
}

pub fn load_ui_state() -> Option<UiState> {
    let content = fs::read_to_string(UI_STATE_PATH).ok()?;
    serde_json::from_str(&content).ok()
}

pub fn save_ui_state(state: &UiState) {
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let _ = fs::write(UI_STATE_PATH, json);
    }
}
