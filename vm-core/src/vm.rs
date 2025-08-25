use kvm_ioctls::{Kvm, VmFd};
use linux_loader::loader::{self, KernelLoader};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::sync::{Arc, Mutex};
use vm_memory::{Bytes, GuestAddress};

use crate::config::VmConfig;
use crate::devices::DeviceManager;
use crate::memory::MemoryManager;
use crate::vcpu::{Vcpu, VcpuState};
use crate::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmSnapshot {
    pub config: VmConfig,
    pub memory_data: Vec<u8>,
    pub memory_regions: Vec<crate::memory::MemoryRegionInfo>,
    pub vcpu_states: Vec<VcpuState>,
    pub device_states: Vec<crate::devices::DeviceState>,
    pub timestamp: u64,
}

pub struct Vm {
    config: VmConfig,
    kvm: Kvm,
    vm_fd: VmFd,
    memory_manager: MemoryManager,
    vcpus: Vec<Arc<Mutex<Vcpu>>>,
    device_manager: DeviceManager,
    is_running: Arc<Mutex<bool>>,
}

impl Vm {
    pub fn new(config: VmConfig) -> Result<Self> {
        config.validate()?;
        
        let kvm = Kvm::new()?;
        
        // Check KVM version
        let api_version = kvm.get_api_version();
        if api_version < 12 {
            return Err(Error::Kvm(kvm_ioctls::Error::new(1)));
        }
        
        let vm_fd = kvm.create_vm()?;
        
        // Create memory manager
        let memory_manager = MemoryManager::new(config.memory_size_bytes())?;
        memory_manager.setup_kvm_memory(&vm_fd)?;
        
        // Create vCPUs
        let mut vcpus = Vec::new();
        for i in 0..config.vcpu_count {
            let vcpu = Vcpu::new(i as u32, &vm_fd)?;
            vcpu.configure(memory_manager.guest_memory())?;
            vcpus.push(Arc::new(Mutex::new(vcpu)));
        }
        
        // Create device manager
        let mut device_manager = DeviceManager::new();
        if let Some(ref disk_path) = config.disk_path {
            device_manager.add_block_device(disk_path.clone())?;
        }
        
        Ok(Self {
            config,
            kvm,
            vm_fd,
            memory_manager,
            vcpus,
            device_manager,
            is_running: Arc::new(Mutex::new(false)),
        })
    }
    
    pub fn load_kernel(&mut self) -> Result<()> {
        let kernel_file = File::open(&self.config.kernel_path)?;
        let guest_memory = self.memory_manager.guest_memory();
        
        let kernel_load = loader::elf::Elf::load(
            guest_memory,
            None,  // No initrd for MVP
            &mut kernel_file.try_clone()?,
            None,  // Default highmem start
        )?;
        
        // Configure boot parameters
        let boot_params_addr = GuestAddress(0x20000);
        loader::configure_system(
            guest_memory,
            boot_params_addr,
            &self.config.kernel_cmdline.as_bytes(),
            None,  // No initrd
        )?;
        
        // Set vCPU entry point
        for vcpu in &self.vcpus {
            let vcpu = vcpu.lock().unwrap();
            let mut regs = vcpu.vcpu_fd.get_regs()?;
            regs.rip = kernel_load.kernel_load.raw_value();
            regs.rsi = boot_params_addr.raw_value();
            vcpu.vcpu_fd.set_regs(&regs)?;
        }
        
        Ok(())
    }
    
    pub fn run(&mut self) -> Result<()> {
        let mut is_running = self.is_running.lock().unwrap();
        if *is_running {
            return Err(Error::AlreadyRunning);
        }
        *is_running = true;
        drop(is_running);
        
        // Load kernel if not already loaded
        self.load_kernel()?;
        
        // Start vCPU threads
        let mut handles = Vec::new();
        
        for vcpu_arc in &self.vcpus {
            let vcpu = vcpu_arc.clone();
            let handle = std::thread::spawn(move || {
                let vcpu = vcpu.lock().unwrap();
                vcpu.run()
            });
            handles.push(handle);
        }
        
        // Wait for all vCPUs to finish
        for handle in handles {
            handle.join().map_err(|e| {
                Error::Vcpu(format!("vCPU thread panicked: {:?}", e))
            })??;
        }
        
        let mut is_running = self.is_running.lock().unwrap();
        *is_running = false;
        
        Ok(())
    }
    
    pub fn pause(&mut self) -> Result<()> {
        let mut is_running = self.is_running.lock().unwrap();
        if !*is_running {
            return Ok(());
        }
        
        // Pause all vCPUs
        for vcpu in &self.vcpus {
            let vcpu = vcpu.lock().unwrap();
            vcpu.pause()?;
        }
        
        *is_running = false;
        Ok(())
    }
    
    pub fn snapshot(&mut self) -> Result<VmSnapshot> {
        // Pause VM if running
        self.pause()?;
        
        // Capture memory
        let memory_data = self.memory_manager.snapshot()?;
        let memory_regions = self.memory_manager.regions().to_vec();
        
        // Capture vCPU states
        let mut vcpu_states = Vec::new();
        for vcpu in &self.vcpus {
            let vcpu = vcpu.lock().unwrap();
            vcpu_states.push(vcpu.snapshot()?);
        }
        
        // Capture device states
        let device_states = self.device_manager.snapshot()?;
        
        // Get current timestamp
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| Error::Other(anyhow::anyhow!("Time error: {}", e)))?
            .as_nanos() as u64;
        
        Ok(VmSnapshot {
            config: self.config.clone(),
            memory_data,
            memory_regions,
            vcpu_states,
            device_states,
            timestamp,
        })
    }
    
    pub fn restore(snapshot: &VmSnapshot) -> Result<Self> {
        // Create new VM with saved config
        let mut vm = Self::new(snapshot.config.clone())?;
        
        // Restore memory
        vm.memory_manager.restore(&snapshot.memory_data, &snapshot.memory_regions)?;
        
        // Restore vCPU states
        for (vcpu, state) in vm.vcpus.iter().zip(snapshot.vcpu_states.iter()) {
            let vcpu = vcpu.lock().unwrap();
            vcpu.restore(state)?;
        }
        
        // Restore device states
        vm.device_manager.restore(&snapshot.device_states)?;
        
        Ok(vm)
    }
    
    pub fn config(&self) -> &VmConfig {
        &self.config
    }
}