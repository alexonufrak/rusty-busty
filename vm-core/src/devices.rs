use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::PathBuf;

use crate::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceState {
    pub device_type: String,
    pub device_id: u32,
    pub state_data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirtioBlockState {
    pub capacity: u64,
    pub disk_path: PathBuf,
}

pub struct VirtioBlock {
    disk_file: File,
    capacity: u64,
    disk_path: PathBuf,
}

impl VirtioBlock {
    pub fn new(disk_path: PathBuf) -> Result<Self> {
        let disk_file = File::open(&disk_path)?;
        let metadata = disk_file.metadata()?;
        let capacity = metadata.len();
        
        Ok(Self {
            disk_file,
            capacity,
            disk_path,
        })
    }
    
    pub fn capacity(&self) -> u64 {
        self.capacity
    }
    
    pub fn snapshot(&self) -> Result<DeviceState> {
        let state = VirtioBlockState {
            capacity: self.capacity,
            disk_path: self.disk_path.clone(),
        };
        
        let state_data = bincode::serialize(&state)
            .map_err(|e| Error::Snapshot(format!("Failed to serialize device state: {}", e)))?;
        
        Ok(DeviceState {
            device_type: "virtio-blk".to_string(),
            device_id: 0,
            state_data,
        })
    }
    
    pub fn restore(state: &DeviceState) -> Result<Self> {
        if state.device_type != "virtio-blk" {
            return Err(Error::Device(format!("Invalid device type: {}", state.device_type)));
        }
        
        let block_state: VirtioBlockState = bincode::deserialize(&state.state_data)
            .map_err(|e| Error::Snapshot(format!("Failed to deserialize device state: {}", e)))?;
        
        Self::new(block_state.disk_path)
    }
}

pub struct DeviceManager {
    block_device: Option<VirtioBlock>,
}

impl DeviceManager {
    pub fn new() -> Self {
        Self {
            block_device: None,
        }
    }
    
    pub fn add_block_device(&mut self, disk_path: PathBuf) -> Result<()> {
        let device = VirtioBlock::new(disk_path)?;
        self.block_device = Some(device);
        Ok(())
    }
    
    pub fn snapshot(&self) -> Result<Vec<DeviceState>> {
        let mut states = Vec::new();
        
        if let Some(ref block) = self.block_device {
            states.push(block.snapshot()?);
        }
        
        Ok(states)
    }
    
    pub fn restore(&mut self, states: &[DeviceState]) -> Result<()> {
        for state in states {
            match state.device_type.as_str() {
                "virtio-blk" => {
                    let device = VirtioBlock::restore(state)?;
                    self.block_device = Some(device);
                }
                _ => {
                    return Err(Error::Device(format!("Unknown device type: {}", state.device_type)));
                }
            }
        }
        
        Ok(())
    }
}