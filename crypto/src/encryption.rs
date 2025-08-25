use aes::Aes256;
use cipher::{KeyInit, KeyIvInit};
use rand::RngCore;
use xts_mode::{get_tweak_default, Xts128};

use crate::{Error, Result};

const SECTOR_SIZE: usize = 4096;
const KEY_SIZE: usize = 32;
const TWEAK_SIZE: usize = 16;

type Aes256Xts = Xts128<Aes256>;

pub fn encrypt_data(data: &[u8], key: &[u8; KEY_SIZE]) -> Result<(Vec<u8>, [u8; TWEAK_SIZE])> {
    if key.len() != KEY_SIZE {
        return Err(Error::InvalidKeyLength {
            expected: KEY_SIZE,
            got: key.len(),
        });
    }
    
    // Generate random tweak
    let mut tweak = [0u8; TWEAK_SIZE];
    rand::thread_rng().fill_bytes(&mut tweak);
    
    // XTS mode requires two keys of equal size
    // We'll derive them from the single key
    let key1 = &key[..16];
    let key2 = &key[16..];
    
    let cipher = Aes256Xts::new(key1.into(), key2.into());
    
    // Encrypt data in sectors
    let mut encrypted = Vec::with_capacity(data.len());
    let mut sector_num = 0u64;
    
    for chunk in data.chunks(SECTOR_SIZE) {
        let mut buffer = chunk.to_vec();
        
        // Pad last sector if needed
        if buffer.len() < SECTOR_SIZE {
            buffer.resize(SECTOR_SIZE, 0);
        }
        
        // Generate tweak for this sector
        let sector_tweak = get_tweak_default(sector_num, &tweak);
        
        // Encrypt sector
        cipher
            .encrypt_sector(&mut buffer, sector_tweak)
            .map_err(|e| Error::Encryption(format!("XTS encryption failed: {}", e)))?;
        
        // Only keep the original data length for the last sector
        if chunk.len() < SECTOR_SIZE {
            buffer.truncate(chunk.len());
        }
        
        encrypted.extend_from_slice(&buffer);
        sector_num += 1;
    }
    
    Ok((encrypted, tweak))
}

pub fn decrypt_data(
    encrypted_data: &[u8],
    key: &[u8; KEY_SIZE],
    tweak: &[u8; TWEAK_SIZE],
) -> Result<Vec<u8>> {
    if key.len() != KEY_SIZE {
        return Err(Error::InvalidKeyLength {
            expected: KEY_SIZE,
            got: key.len(),
        });
    }
    
    // XTS mode requires two keys of equal size
    let key1 = &key[..16];
    let key2 = &key[16..];
    
    let cipher = Aes256Xts::new(key1.into(), key2.into());
    
    // Decrypt data in sectors
    let mut decrypted = Vec::with_capacity(encrypted_data.len());
    let mut sector_num = 0u64;
    
    for chunk in encrypted_data.chunks(SECTOR_SIZE) {
        let mut buffer = chunk.to_vec();
        
        // Pad last sector if needed
        let original_len = buffer.len();
        if buffer.len() < SECTOR_SIZE {
            buffer.resize(SECTOR_SIZE, 0);
        }
        
        // Generate tweak for this sector
        let sector_tweak = get_tweak_default(sector_num, tweak);
        
        // Decrypt sector
        cipher
            .decrypt_sector(&mut buffer, sector_tweak)
            .map_err(|e| Error::Decryption(format!("XTS decryption failed: {}", e)))?;
        
        // Only keep the original data length for the last sector
        if original_len < SECTOR_SIZE {
            buffer.truncate(original_len);
        }
        
        decrypted.extend_from_slice(&buffer);
        sector_num += 1;
    }
    
    Ok(decrypted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kdf::{derive_key, generate_salt};
    
    #[test]
    fn test_encrypt_decrypt() {
        let password = "test_password_123";
        let salt = generate_salt();
        let key = derive_key(password, &salt).unwrap();
        
        let original_data = b"Hello, World! This is a test of the encryption system.";
        
        let (encrypted, tweak) = encrypt_data(original_data, &key).unwrap();
        assert_ne!(encrypted, original_data);
        
        let decrypted = decrypt_data(&encrypted, &key, &tweak).unwrap();
        assert_eq!(decrypted, original_data);
    }
    
    #[test]
    fn test_large_data() {
        let password = "test_password_123";
        let salt = generate_salt();
        let key = derive_key(password, &salt).unwrap();
        
        // Create data larger than one sector
        let original_data = vec![0x42u8; SECTOR_SIZE * 3 + 1234];
        
        let (encrypted, tweak) = encrypt_data(&original_data, &key).unwrap();
        assert_ne!(encrypted, original_data);
        assert_eq!(encrypted.len(), original_data.len());
        
        let decrypted = decrypt_data(&encrypted, &key, &tweak).unwrap();
        assert_eq!(decrypted, original_data);
    }
    
    #[test]
    fn test_wrong_key() {
        let password1 = "password1";
        let password2 = "password2";
        let salt = generate_salt();
        
        let key1 = derive_key(password1, &salt).unwrap();
        let key2 = derive_key(password2, &salt).unwrap();
        
        let original_data = b"Secret data";
        
        let (encrypted, tweak) = encrypt_data(original_data, &key1).unwrap();
        let decrypted = decrypt_data(&encrypted, &key2, &tweak).unwrap();
        
        // Wrong key should produce different data
        assert_ne!(decrypted, original_data);
    }
}