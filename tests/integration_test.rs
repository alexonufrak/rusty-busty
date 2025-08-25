use crypto::{derive_key, encrypt_data, decrypt_data, generate_salt};
use std::fs;
use std::path::PathBuf;

#[test]
fn test_encryption_roundtrip() {
    let password = "test_password_123";
    let salt = generate_salt();
    let key = derive_key(password, &salt).unwrap();
    
    let data = b"This is test data for encryption";
    let (encrypted, tweak) = encrypt_data(data, &key).unwrap();
    
    assert_ne!(encrypted, data);
    
    let decrypted = decrypt_data(&encrypted, &key, &tweak).unwrap();
    assert_eq!(decrypted, data);
}

#[test]
fn test_large_data_encryption() {
    let password = "test_password_456";
    let salt = generate_salt();
    let key = derive_key(password, &salt).unwrap();
    
    // Create 10MB of test data
    let data = vec![42u8; 10 * 1024 * 1024];
    let (encrypted, tweak) = encrypt_data(&data, &key).unwrap();
    
    assert_eq!(encrypted.len(), data.len());
    
    let decrypted = decrypt_data(&encrypted, &key, &tweak).unwrap();
    assert_eq!(decrypted, data);
}

#[test]
fn test_snapshot_format() {
    use snapshot::format::{EncryptedSnapshot, MAGIC_NUMBER, FORMAT_VERSION};
    
    let salt = [1u8; 32];
    let tweak = [2u8; 16];
    let data = vec![3u8; 100];
    
    let snapshot = EncryptedSnapshot::new(salt, tweak, data.clone());
    
    assert_eq!(snapshot.magic, *MAGIC_NUMBER);
    assert_eq!(snapshot.version, FORMAT_VERSION);
    assert_eq!(snapshot.salt, salt);
    assert_eq!(snapshot.tweak, tweak);
    assert_eq!(snapshot.encrypted_data, data);
    
    assert!(snapshot.validate().is_ok());
}

#[test]
fn test_invalid_snapshot_format() {
    use snapshot::format::EncryptedSnapshot;
    
    let mut snapshot = EncryptedSnapshot {
        magic: *b"WRONGMAG",
        version: 1,
        salt: [0u8; 32],
        tweak: [0u8; 16],
        encrypted_data: vec![],
    };
    
    assert!(snapshot.validate().is_err());
    
    snapshot.magic = *snapshot::format::MAGIC_NUMBER;
    snapshot.version = 999;
    
    assert!(snapshot.validate().is_err());
}