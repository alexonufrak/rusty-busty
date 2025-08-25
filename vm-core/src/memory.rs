use kvm_bindings::kvm_userspace_memory_region;
use kvm_ioctls::VmFd;
use serde::{Deserialize, Serialize};
use vm_memory::{
    Address, Bytes, GuestAddress, GuestMemory, GuestMemoryMmap, GuestMemoryRegion,
    GuestRegionMmap, MmapRegion,
};

use crate::{Error, Result};

const GUEST_MEM_START: u64 = 0x0;
const MEM_32BIT_GAP_START: u64 = 0xE000_0000;
const MEM_32BIT_GAP_SIZE: u64 = 0x2000_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryRegionInfo {
    pub guest_addr: u64,
    pub size: u64,
    pub flags: u32,
}

pub struct MemoryManager {
    guest_memory: GuestMemoryMmap,
    regions: Vec<MemoryRegionInfo>,
}

impl MemoryManager {
    pub fn new(memory_size: usize) -> Result<Self> {
        let mut regions = Vec::new();
        
        // Create memory regions avoiding the 32-bit MMIO gap
        if memory_size as u64 <= MEM_32BIT_GAP_START {
            // Single region if memory fits before the gap
            regions.push((
                GuestAddress(GUEST_MEM_START),
                memory_size,
            ));
        } else {
            // Split memory around the gap
            let before_gap = MEM_32BIT_GAP_START;
            let after_gap = memory_size as u64 - before_gap;
            
            regions.push((
                GuestAddress(GUEST_MEM_START),
                before_gap as usize,
            ));
            
            regions.push((
                GuestAddress(MEM_32BIT_GAP_START + MEM_32BIT_GAP_SIZE),
                after_gap as usize,
            ));
        }
        
        let guest_memory = GuestMemoryMmap::from_ranges(&regions)
            .map_err(|e| Error::Memory(format!("Failed to create guest memory: {}", e)))?;
        
        let region_info: Vec<MemoryRegionInfo> = regions
            .iter()
            .map(|(addr, size)| MemoryRegionInfo {
                guest_addr: addr.raw_value(),
                size: *size as u64,
                flags: 0,
            })
            .collect();
        
        Ok(Self {
            guest_memory,
            regions: region_info,
        })
    }
    
    pub fn setup_kvm_memory(&self, vm_fd: &VmFd) -> Result<()> {
        for (slot, region) in self.guest_memory.iter().enumerate() {
            let memory_region = kvm_userspace_memory_region {
                slot: slot as u32,
                guest_phys_addr: region.start_addr().raw_value(),
                memory_size: region.len(),
                userspace_addr: region.as_ptr() as u64,
                flags: 0,
            };
            
            unsafe {
                vm_fd.set_user_memory_region(memory_region)?;
            }
        }
        
        Ok(())
    }
    
    pub fn guest_memory(&self) -> &GuestMemoryMmap {
        &self.guest_memory
    }
    
    pub fn regions(&self) -> &[MemoryRegionInfo] {
        &self.regions
    }
    
    pub fn snapshot(&self) -> Result<Vec<u8>> {
        let mut snapshot_data = Vec::new();
        
        for region in self.guest_memory.iter() {
            let mut region_data = vec![0u8; region.len()];
            self.guest_memory
                .read(&mut region_data, region.start_addr())
                .map_err(|e| Error::Snapshot(format!("Failed to read memory region: {}", e)))?;
            snapshot_data.extend_from_slice(&region_data);
        }
        
        Ok(snapshot_data)
    }
    
    pub fn restore(&mut self, data: &[u8], regions: &[MemoryRegionInfo]) -> Result<()> {
        let mut offset = 0;
        
        for (region, info) in self.guest_memory.iter().zip(regions.iter()) {
            let size = info.size as usize;
            if offset + size > data.len() {
                return Err(Error::Snapshot("Snapshot data too small".to_string()));
            }
            
            self.guest_memory
                .write(&data[offset..offset + size], region.start_addr())
                .map_err(|e| Error::Snapshot(format!("Failed to restore memory region: {}", e)))?;
            
            offset += size;
        }
        
        Ok(())
    }
}