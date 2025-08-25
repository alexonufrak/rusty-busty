use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("VM error: {0}")]
    Vm(#[from] vm_core::Error),
    
    #[error("Crypto error: {0}")]
    Crypto(#[from] crypto::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] bincode::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Invalid snapshot format: {0}")]
    InvalidFormat(String),
    
    #[error("Unsupported version: {version}")]
    UnsupportedVersion { version: u32 },
    
    #[error("Checksum mismatch")]
    ChecksumMismatch,
    
    #[error("Invalid magic number")]
    InvalidMagic,
    
    #[error("Snapshot too large: {size} bytes")]
    TooLarge { size: usize },
}

pub type Result<T> = std::result::Result<T, Error>;