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
