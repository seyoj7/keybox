use keybox_rs::core::crypto::{self, CryptoError};

#[test]
fn encrypt_decrypt_roundtrip_and_fresh_nonce() {
    let salt = crypto::generate_salt();
    let key = crypto::derive_key("master-pass", &salt).expect("derive key");
    let plaintext = b"hello encrypted keybox";

    let (ct1, nonce1) = crypto::encrypt(&key, plaintext).expect("first encrypt");
    let (ct2, nonce2) = crypto::encrypt(&key, plaintext).expect("second encrypt");

    assert_ne!(nonce1, nonce2, "nonce must be fresh on every encrypt");
    assert_ne!(ct1, ct2, "ciphertexts must differ");

    let pt = crypto::decrypt(&key, &nonce1, &ct1).expect("decrypt");
    assert_eq!(pt.as_slice(), plaintext);
}

#[test]
fn wrong_key_and_tampered_ciphertext_fail() {
    let salt = crypto::generate_salt();
    let key = crypto::derive_key("right-pass", &salt).expect("derive key");
    let wrong_key = crypto::derive_key("wrong-pass", &salt).expect("derive wrong key");

    let (mut ct, nonce) = crypto::encrypt(&key, b"secret").expect("encrypt");
    assert!(matches!(
        crypto::decrypt(&wrong_key, &nonce, &ct),
        Err(CryptoError::DecryptFailed)
    ));

    ct[0] ^= 0xff;
    assert!(matches!(
        crypto::decrypt(&key, &nonce, &ct),
        Err(CryptoError::DecryptFailed)
    ));
}
