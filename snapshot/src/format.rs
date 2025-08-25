use serde::{Deserialize, Serialize};

pub const MAGIC_NUMBER: &[u8; 8] = b"RUSTSNAP";
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedSnapshot {
    pub magic: [u8; 8],
    pub version: u32,
    pub salt: [u8; 32],
    pub tweak: [u8; 16],
    pub encrypted_data: Vec<u8>,
}

impl EncryptedSnapshot {
    pub fn new(salt: [u8; 32], tweak: [u8; 16], encrypted_data: Vec<u8>) -> Self {
        Self {
            magic: *MAGIC_NUMBER,
            version: FORMAT_VERSION,
            salt,
            tweak,
            encrypted_data,
        }
    }
    
    pub fn validate(&self) -> crate::Result<()> {
        if self.magic != *MAGIC_NUMBER {
            return Err(crate::Error::InvalidMagic);
        }
        
        if self.version != FORMAT_VERSION {
            return Err(crate::Error::UnsupportedVersion {
                version: self.version,
            });
        }
        
        Ok(())
    }
}