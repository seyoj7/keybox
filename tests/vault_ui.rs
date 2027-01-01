use keybox_rs::core::model::{SeedPhraseEntry, VaultEntry};
use keybox_rs::screens::vault::{VaultState, move_id, shorten_wallet_address};

#[test]
fn auto_lock_options_and_fallback() {
    let s = VaultState::default().with_auto_lock(Some("5 minutes"));
    assert_eq!(s.auto_lock(), "5 minutes");
    assert_eq!(s.auto_lock_secs(), Some(300.0));

    let s = VaultState::default().with_auto_lock(Some("15 minutes"));
    assert_eq!(s.auto_lock(), "15 minutes");
    assert_eq!(s.auto_lock_secs(), Some(900.0));

    let s = VaultState::default().with_auto_lock(Some("1 hour"));
    assert_eq!(s.auto_lock(), "1 hour");
    assert_eq!(s.auto_lock_secs(), Some(3600.0));

    let s = VaultState::default().with_auto_lock(Some("Never"));
    assert_eq!(s.auto_lock(), "Never");
    assert_eq!(s.auto_lock_secs(), None);

    let s = VaultState::default().with_auto_lock(Some("invalid"));
    assert_eq!(s.auto_lock(), "5 minutes");
    assert_eq!(s.auto_lock_secs(), Some(300.0));

    let s = VaultState::default().with_auto_lock(None);
    assert_eq!(s.auto_lock(), "5 minutes");
    assert_eq!(s.auto_lock_secs(), Some(300.0));
}

#[test]
fn shorten_wallet_address_formats_and_preserves_short() {
    assert_eq!(
        shorten_wallet_address("0x1234567890abcdef1234567890abcdef12345678"),
        "0x12...45678"
    );
    assert_eq!(
        shorten_wallet_address("  0x1234567890abcdef  "),
        "0x12...bcdef"
    );
    assert_eq!(shorten_wallet_address("123456789"), "123456789");
    assert_eq!(shorten_wallet_address("short"), "short");
}

#[test]
fn move_id_reorders_correctly() {
    assert_eq!(move_id(&[1, 2, 3], 3, 1, true), Some(vec![3, 1, 2]));
    assert_eq!(move_id(&[1, 2, 3], 1, 3, false), Some(vec![2, 3, 1]));
    assert_eq!(move_id(&[1, 2, 3], 2, 2, true), None);
    assert_eq!(move_id(&[1, 2, 3], 1, 9, true), None);
    assert_eq!(move_id(&[1, 2, 3], 1, 2, true), None);
}

#[test]
fn clear_sensitive_wipes_edit_forms_dropdown_and_search() {
    let mut state = VaultState::default();
    state.begin_edit_entry(VaultEntry {
        id: 1,
        website: "Example".to_owned(),
        username: "alice".to_owned(),
        password: "super-secret-password".to_owned(),
        profile: "Default".to_owned(),
        icon: None,
        color: None,
        created_at: "0".to_owned(),
        updated_at: "0".to_owned(),
    });
    state.begin_edit_phrase(SeedPhraseEntry {
        id: 2,
        name: "0x12...34567".to_owned(),
        phrase: "one two three four five six".to_owned(),
        profile: "Default".to_owned(),
        created_at: "0".to_owned(),
        updated_at: "0".to_owned(),
    });
    state.set_revealed_entry(1, "super-secret-password".to_owned());
    state.set_revealed_phrase(2, "one two three four five six".to_owned());
    state.set_search_for_test("Example");
    state.set_open_dropdown_for_test("auto_lock_select");

    assert!(state.has_sensitive_state());

    state.clear_sensitive();

    assert!(!state.has_sensitive_state());
    assert!(!state.is_entry_revealed(1));
    assert!(!state.is_phrase_revealed(2));
}
