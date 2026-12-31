use keybox_rs::core::storage::UiState;

#[test]
fn ui_state_defaults_missing_optional_fields() {
    let json = r#"{
        "window_width": 1080.0,
        "window_height": 720.0,
        "sidebar_width": 260.0
    }"#;
    let state: UiState = serde_json::from_str(json).expect("deserialize legacy ui state");

    assert_eq!(state.window_width, 1080.0);
    assert_eq!(state.window_height, 720.0);
    assert_eq!(state.sidebar_width, 260.0);
    assert_eq!(state.window_x, None);
    assert_eq!(state.window_y, None);
}

#[test]
fn ui_state_roundtrips_position() {
    let original = UiState {
        window_width: 1200.0,
        window_height: 800.0,
        window_x: Some(150.0),
        window_y: Some(90.0),
        sidebar_width: 240.0,
    };

    let json = serde_json::to_string(&original).expect("serialize ui state");
    let loaded: UiState = serde_json::from_str(&json).expect("deserialize ui state");

    assert_eq!(loaded.window_width, 1200.0);
    assert_eq!(loaded.window_height, 800.0);
    assert_eq!(loaded.window_x, Some(150.0));
    assert_eq!(loaded.window_y, Some(90.0));
    assert_eq!(loaded.sidebar_width, 240.0);
}
