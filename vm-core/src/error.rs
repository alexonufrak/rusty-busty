use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("KVM error: {0}")]
    Kvm(#[from] kvm_ioctls::Error),
    
    #[error("Memory error: {0}")]
    Memory(String),
    
    #[error("vCPU error: {0}")]
    Vcpu(String),
    
    #[error("Device error: {0}")]
    Device(String),
    
    #[error("Kernel loader error: {0}")]
    KernelLoader(#[from] linux_loader::loader::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("VM not initialized")]
    NotInitialized,
    
    #[error("VM already running")]
    AlreadyRunning,
    
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
    
    #[error("Snapshot error: {0}")]
    Snapshot(String),
    
    #[error("Other error: {0}")]
    Other(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, Error>;