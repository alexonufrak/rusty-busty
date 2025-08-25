use argon2::{Algorithm, Argon2, Params, Version};
use rand::RngCore;

use crate::{Error, Result};

const SALT_SIZE: usize = 32;
const KEY_SIZE: usize = 32;
const ARGON2_MEMORY_KB: u32 = 65536;  // 64MB
const ARGON2_ITERATIONS: u32 = 2;
const ARGON2_PARALLELISM: u32 = 4;

pub fn generate_salt() -> [u8; SALT_SIZE] {
    let mut salt = [0u8; SALT_SIZE];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}

pub fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; KEY_SIZE]> {
    if salt.len() != SALT_SIZE {
        return Err(Error::InvalidData(format!(
            "Invalid salt size: expected {}, got {}",
            SALT_SIZE,
            salt.len()
        )));
    }
    
    let params = Params::new(
        ARGON2_MEMORY_KB,
        ARGON2_ITERATIONS,
        ARGON2_PARALLELISM,
        Some(KEY_SIZE),
    )?;
    
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    
    let mut key = [0u8; KEY_SIZE];
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| Error::KeyDerivation(format!("Argon2 hashing failed: {}", e)))?;
    
    Ok(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_salt_generation() {
        let salt1 = generate_salt();
        let salt2 = generate_salt();
        assert_ne!(salt1, salt2);
        assert_eq!(salt1.len(), SALT_SIZE);
    }
    
    #[test]
    fn test_key_derivation() {
        let salt = generate_salt();
        let password = "test_password_123";
        
        let key1 = derive_key(password, &salt).unwrap();
        let key2 = derive_key(password, &salt).unwrap();
        
        assert_eq!(key1, key2);
        assert_eq!(key1.len(), KEY_SIZE);
    }
    
    #[test]
    fn test_different_passwords() {
        let salt = generate_salt();
        
        let key1 = derive_key("password1", &salt).unwrap();
        let key2 = derive_key("password2", &salt).unwrap();
        
        assert_ne!(key1, key2);
    }
    
    #[test]
    fn test_different_salts() {
        let password = "test_password";
        let salt1 = generate_salt();
        let salt2 = generate_salt();
        
        let key1 = derive_key(password, &salt1).unwrap();
        let key2 = derive_key(password, &salt2).unwrap();
        
        assert_ne!(key1, key2);
    }
}