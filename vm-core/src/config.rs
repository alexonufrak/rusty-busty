use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmConfig {
    pub memory_size_mb: u32,
    pub vcpu_count: u8,
    pub kernel_path: PathBuf,
    pub disk_path: Option<PathBuf>,
    pub kernel_cmdline: String,
}

impl Default for VmConfig {
    fn default() -> Self {
        Self {
            memory_size_mb: 2048,  // 2GB
            vcpu_count: 2,
            kernel_path: PathBuf::new(),
            disk_path: None,
            kernel_cmdline: "console=ttyS0 reboot=k panic=1".to_string(),
        }
    }
}

impl VmConfig {
    pub fn memory_size_bytes(&self) -> usize {
        (self.memory_size_mb as usize) * 1024 * 1024
    }
    
    pub fn validate(&self) -> crate::Result<()> {
        if self.memory_size_mb == 0 || self.memory_size_mb > 65536 {
            return Err(crate::Error::InvalidConfig(
                format!("Invalid memory size: {} MB", self.memory_size_mb)
            ));
        }
        
        if self.vcpu_count == 0 || self.vcpu_count > 255 {
            return Err(crate::Error::InvalidConfig(
                format!("Invalid vCPU count: {}", self.vcpu_count)
            ));
        }
        
        if !self.kernel_path.exists() {
            return Err(crate::Error::InvalidConfig(
                format!("Kernel path does not exist: {:?}", self.kernel_path)
            ));
        }
        
        if let Some(ref disk_path) = self.disk_path {
            if !disk_path.exists() {
                return Err(crate::Error::InvalidConfig(
                    format!("Disk path does not exist: {:?}", disk_path)
                ));
            }
        }
        
        Ok(())
    }
}