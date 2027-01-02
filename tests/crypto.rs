use keybox::core::crypto::{self, CryptoError, KEY_LEN, NONCE_LEN, SALT_LEN, TAG_LEN};

#[test]
fn generate_salt_has_expected_length_and_uniqueness() {
    let s1 = crypto::generate_salt();
    let s2 = crypto::generate_salt();
    assert_eq!(s1.len(), SALT_LEN);
    assert_eq!(s2.len(), SALT_LEN);
    assert_ne!(s1, s2);
}

#[test]
fn derive_key_is_deterministic_and_sensitive_to_inputs() {
    let salt1 = crypto::generate_salt();
    let salt2 = crypto::generate_salt();

    let k1 = crypto::derive_key("same-password", &salt1).expect("derive k1");
    let k2 = crypto::derive_key("same-password", &salt1).expect("derive k2");
    let k_diff_pw = crypto::derive_key("other-password", &salt1).expect("derive diff pw");
    let k_diff_salt = crypto::derive_key("same-password", &salt2).expect("derive diff salt");

    assert_eq!(k1.len(), KEY_LEN);
    assert_eq!(*k1, *k2);
    assert_ne!(*k1, *k_diff_pw);
    assert_ne!(*k1, *k_diff_salt);
}

#[test]
fn encrypt_decrypt_roundtrip_and_fresh_nonce() {
    let salt = crypto::generate_salt();
    let key = crypto::derive_key("master-pass", &salt).expect("derive key");
    let plaintext = b"hello encrypted keybox";

    let (ct1, nonce1) = crypto::encrypt(&key, plaintext).expect("first encrypt");
    let (ct2, nonce2) = crypto::encrypt(&key, plaintext).expect("second encrypt");

    assert_eq!(nonce1.len(), NONCE_LEN);
    assert_ne!(nonce1, nonce2, "nonce must be fresh on every encrypt");
    assert_ne!(ct1, ct2, "ciphertexts must differ");

    let pt = crypto::decrypt(&key, &nonce1, &ct1).expect("decrypt");
    assert_eq!(pt.as_slice(), plaintext);
}

#[test]
fn encrypt_decrypt_empty_and_large_plaintexts() {
    let key = [0x42u8; KEY_LEN];

    let (ct_empty, nonce_empty) = crypto::encrypt(&key, b"").expect("encrypt empty");
    assert_eq!(ct_empty.len(), TAG_LEN);
    let pt_empty = crypto::decrypt(&key, &nonce_empty, &ct_empty).expect("decrypt empty");
    assert!(pt_empty.is_empty());

    let large = vec![0xABu8; 64 * 1024];
    let (ct_large, nonce_large) = crypto::encrypt(&key, &large).expect("encrypt large");
    let pt_large = crypto::decrypt(&key, &nonce_large, &ct_large).expect("decrypt large");
    assert_eq!(pt_large.as_slice(), large.as_slice());
}

#[test]
fn wrong_key_wrong_nonce_and_tampered_ciphertext_fail() {
    let salt = crypto::generate_salt();
    let key = crypto::derive_key("right-pass", &salt).expect("derive key");
    let wrong_key = crypto::derive_key("wrong-pass", &salt).expect("derive wrong key");

    let (mut ct, nonce) = crypto::encrypt(&key, b"secret").expect("encrypt");
    assert!(matches!(
        crypto::decrypt(&wrong_key, &nonce, &ct),
        Err(CryptoError::DecryptFailed)
    ));

    let mut bad_nonce = nonce;
    bad_nonce[0] ^= 0x01;
    assert!(matches!(
        crypto::decrypt(&key, &bad_nonce, &ct),
        Err(CryptoError::DecryptFailed)
    ));

    ct[0] ^= 0xff;
    assert!(matches!(
        crypto::decrypt(&key, &nonce, &ct),
        Err(CryptoError::DecryptFailed)
    ));
}

#[test]
fn decrypt_rejects_invalid_nonce_and_short_ciphertext() {
    let key = [0x11u8; KEY_LEN];
    let valid_nonce = [0u8; NONCE_LEN];
    let valid_ct = [0u8; TAG_LEN];

    for bad_nonce in [
        &[][..],
        &[0u8; NONCE_LEN - 1][..],
        &[0u8; NONCE_LEN + 1][..],
    ] {
        assert!(matches!(
            crypto::decrypt(&key, bad_nonce, &valid_ct),
            Err(CryptoError::InvalidData)
        ));
    }

    for short_ct in [&[][..], &[0u8; TAG_LEN - 1][..]] {
        assert!(matches!(
            crypto::decrypt(&key, &valid_nonce, short_ct),
            Err(CryptoError::InvalidData)
        ));
    }
}

#[test]
fn crypto_error_display_messages_are_non_empty() {
    for err in [
        CryptoError::InvalidData,
        CryptoError::DecryptFailed,
        CryptoError::KeyDerivationFailed,
        CryptoError::EncryptFailed,
    ] {
        assert!(!err.to_string().is_empty());
    }
}
