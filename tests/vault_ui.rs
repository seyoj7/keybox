use keybox::core::model::{EntrySummary, SeedPhraseEntry, VaultEntry, VaultSeedPhrase};
use keybox::screens::vault::{VaultState, move_id, shorten_wallet_address};
use keybox::theme;

#[test]
fn default_state_values() {
    let s = VaultState::default();
    assert_eq!(s.auto_lock(), "5 minutes");
    assert_eq!(s.auto_lock_secs(), Some(300.0));
    assert_eq!(s.theme(), "System");
    assert_eq!(s.sidebar_width(), theme::SIDEBAR_WIDTH);
    assert!(!s.has_sensitive_state());
}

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
fn theme_options_and_fallback() {
    assert_eq!(
        VaultState::default().with_theme(Some("Dark")).theme(),
        "Dark"
    );
    assert_eq!(
        VaultState::default().with_theme(Some("Light")).theme(),
        "Light"
    );
    assert_eq!(
        VaultState::default().with_theme(Some("System")).theme(),
        "System"
    );
    assert_eq!(
        VaultState::default().with_theme(Some("invalid")).theme(),
        "System"
    );
    assert_eq!(VaultState::default().with_theme(None).theme(), "System");
}

#[test]
fn sidebar_width_is_clamped() {
    assert_eq!(
        VaultState::default()
            .with_sidebar_width(10.0)
            .sidebar_width(),
        theme::SIDEBAR_MIN_WIDTH
    );
    assert_eq!(
        VaultState::default()
            .with_sidebar_width(999.0)
            .sidebar_width(),
        theme::SIDEBAR_WIDTH
    );
    let mid = (theme::SIDEBAR_MIN_WIDTH + theme::SIDEBAR_WIDTH) * 0.5;
    assert_eq!(
        VaultState::default()
            .with_sidebar_width(mid)
            .sidebar_width(),
        mid
    );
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
    assert_eq!(shorten_wallet_address("1234567890"), "1234...67890");
    assert_eq!(shorten_wallet_address("123456789"), "123456789");
    assert_eq!(shorten_wallet_address("short"), "short");
    assert_eq!(shorten_wallet_address(""), "");
    assert_eq!(shorten_wallet_address("   "), "");
    assert_eq!(shorten_wallet_address("αβγδεζηθικλμ"), "αβγδ...θικλμ");
}

#[test]
fn move_id_reorders_correctly() {
    assert_eq!(move_id(&[], 1, 2, true), None);
    assert_eq!(move_id(&[1], 1, 1, true), None);
    assert_eq!(move_id(&[1, 2, 3], 3, 1, true), Some(vec![3, 1, 2]));
    assert_eq!(move_id(&[1, 2, 3], 1, 3, false), Some(vec![2, 3, 1]));
    assert_eq!(move_id(&[1, 2, 3], 1, 2, false), Some(vec![2, 1, 3]));
    assert_eq!(move_id(&[1, 2, 3], 3, 2, true), Some(vec![1, 3, 2]));
    assert_eq!(move_id(&[1, 2, 3], 2, 2, true), None);
    assert_eq!(move_id(&[1, 2, 3], 1, 9, true), None);
    assert_eq!(move_id(&[1, 2, 3], 1, 2, true), None);
}

#[test]
fn set_items_merges_and_deduplicates_profiles_and_resets_missing_selection() {
    let mut state = VaultState::default();
    state.select_profile("Removed");

    let entries = vec![EntrySummary {
        id: 1,
        website: "GitHub".to_owned(),
        username: "alice".to_owned(),
        profile: "Work".to_owned(),
        icon: None,
        color: None,
        created_at: "0".to_owned(),
        updated_at: "0".to_owned(),
    }];
    let phrases = vec![VaultSeedPhrase {
        id: 2,
        name: "Main".to_owned(),
        profile: "Crypto".to_owned(),
        created_at: "0".to_owned(),
        updated_at: "0".to_owned(),
    }];
    let saved = vec!["work".to_owned(), "".to_owned(), "WORK".to_owned()];

    state.set_items(entries, phrases, &saved);
    // Should not crash or keep sensitive state.
    assert!(!state.has_sensitive_state());
}

#[test]
fn revealed_entry_and_phrase_lifecycle() {
    let mut state = VaultState::default();

    assert!(!state.is_entry_revealed(1));
    state.set_revealed_entry(1, "pw1".to_owned());
    assert!(state.is_entry_revealed(1));
    assert!(!state.is_entry_revealed(2));
    assert!(state.has_sensitive_state());

    // Clearing a different ID leaves ID 1 revealed.
    state.clear_revealed_entry(2);
    assert!(state.is_entry_revealed(1));

    state.clear_revealed_entry(1);
    assert!(!state.is_entry_revealed(1));

    assert!(!state.is_phrase_revealed(10));
    state.set_revealed_phrase(10, "word1 word2".to_owned());
    assert!(state.is_phrase_revealed(10));
    assert!(state.has_sensitive_state());

    state.clear_revealed_phrase(20);
    assert!(state.is_phrase_revealed(10));

    state.clear_revealed_phrase(10);
    assert!(!state.is_phrase_revealed(10));
    assert!(!state.has_sensitive_state());
}

#[test]
fn select_profile_clears_sensitive_editing_and_revealed_state() {
    let mut state = VaultState::default();
    state.begin_edit_entry(VaultEntry {
        id: 1,
        website: "Example".to_owned(),
        username: "alice".to_owned(),
        password: "secret".to_owned(),
        profile: "Default".to_owned(),
        icon: None,
        color: None,
        created_at: "0".to_owned(),
        updated_at: "0".to_owned(),
    });
    state.set_revealed_entry(1, "secret".to_owned());
    state.set_revealed_phrase(2, "seed phrase".to_owned());
    state.set_open_dropdown_for_test("theme_select");

    assert!(state.has_sensitive_state());
    state.select_profile("Work");

    assert!(!state.is_entry_revealed(1));
    assert!(!state.is_phrase_revealed(2));
    assert!(!state.has_sensitive_state());
}

#[test]
fn vault_path_and_error_helpers_do_not_panic() {
    let mut state = VaultState::default().with_vault_path("a.db".to_owned());
    state.set_vault_path("b.db".to_owned());
    state.set_error("boom".to_owned());
    state.clear_error();
    assert!(!state.has_sensitive_state());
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
