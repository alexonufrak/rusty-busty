use kvm_bindings::{
    kvm_fpu, kvm_lapic_state, kvm_mp_state, kvm_msr_entry, kvm_regs, kvm_sregs, kvm_xcrs,
    kvm_xsave, KVM_MP_STATE_RUNNABLE,
};
use kvm_ioctls::{VcpuFd, VmFd};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::thread;
use vm_memory::GuestMemoryMmap;

use crate::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VcpuState {
    pub id: u32,
    pub regs: kvm_regs,
    pub sregs: kvm_sregs,
    pub fpu: kvm_fpu,
    pub lapic: kvm_lapic_state,
    pub mp_state: kvm_mp_state,
    pub xcrs: kvm_xcrs,
    pub xsave: kvm_xsave,
    pub msrs: Vec<kvm_msr_entry>,
}

pub struct Vcpu {
    pub(crate) id: u32,
    pub(crate) vcpu_fd: VcpuFd,
    pub(crate) is_running: Arc<Mutex<bool>>,
}

impl Vcpu {
    pub fn new(id: u32, vm_fd: &VmFd) -> Result<Self> {
        let vcpu_fd = vm_fd.create_vcpu(id as u64)?;
        
        Ok(Self {
            id,
            vcpu_fd,
            is_running: Arc::new(Mutex::new(false)),
        })
    }
    
    pub fn configure(&self, guest_memory: &GuestMemoryMmap) -> Result<()> {
        // Configure CPUID
        let mut cpuid = self.vcpu_fd.get_supported_cpuid(256)?;
        self.vcpu_fd.set_cpuid2(&cpuid)?;
        
        // Set up special registers
        let mut sregs = self.vcpu_fd.get_sregs()?;
        configure_sregs(&mut sregs);
        self.vcpu_fd.set_sregs(&sregs)?;
        
        // Set up general purpose registers
        let mut regs = self.vcpu_fd.get_regs()?;
        configure_regs(&mut regs);
        self.vcpu_fd.set_regs(&regs)?;
        
        // Set MP state to runnable
        let mp_state = kvm_mp_state {
            mp_state: KVM_MP_STATE_RUNNABLE,
        };
        self.vcpu_fd.set_mp_state(mp_state)?;
        
        Ok(())
    }
    
    pub fn run(&self) -> Result<()> {
        let mut is_running = self.is_running.lock().unwrap();
        if *is_running {
            return Err(Error::AlreadyRunning);
        }
        *is_running = true;
        drop(is_running);
        
        loop {
            match self.vcpu_fd.run() {
                Ok(run) => {
                    // Handle exit reasons
                    // For MVP, we'll just break on any exit
                    break;
                }
                Err(e) => {
                    let mut is_running = self.is_running.lock().unwrap();
                    *is_running = false;
                    return Err(Error::Vcpu(format!("vCPU {} run error: {}", self.id, e)));
                }
            }
        }
        
        let mut is_running = self.is_running.lock().unwrap();
        *is_running = false;
        Ok(())
    }
    
    pub fn pause(&self) -> Result<()> {
        // In a real implementation, we'd signal the vCPU thread to pause
        // For now, we'll just mark it as not running
        let mut is_running = self.is_running.lock().unwrap();
        *is_running = false;
        Ok(())
    }
    
    pub fn snapshot(&self) -> Result<VcpuState> {
        Ok(VcpuState {
            id: self.id,
            regs: self.vcpu_fd.get_regs()?,
            sregs: self.vcpu_fd.get_sregs()?,
            fpu: self.vcpu_fd.get_fpu()?,
            lapic: self.vcpu_fd.get_lapic()?,
            mp_state: self.vcpu_fd.get_mp_state()?,
            xcrs: self.vcpu_fd.get_xcrs()?,
            xsave: self.vcpu_fd.get_xsave()?,
            msrs: self.get_msrs()?,
        })
    }
    
    pub fn restore(&self, state: &VcpuState) -> Result<()> {
        self.vcpu_fd.set_regs(&state.regs)?;
        self.vcpu_fd.set_sregs(&state.sregs)?;
        self.vcpu_fd.set_fpu(&state.fpu)?;
        self.vcpu_fd.set_lapic(&state.lapic)?;
        self.vcpu_fd.set_mp_state(state.mp_state)?;
        self.vcpu_fd.set_xcrs(&state.xcrs)?;
        self.vcpu_fd.set_xsave(&state.xsave)?;
        self.set_msrs(&state.msrs)?;
        
        Ok(())
    }
    
    fn get_msrs(&self) -> Result<Vec<kvm_msr_entry>> {
        // For MVP, we'll just save essential MSRs
        // In production, this would be more comprehensive
        Ok(Vec::new())
    }
    
    fn set_msrs(&self, msrs: &[kvm_msr_entry]) -> Result<()> {
        // For MVP, we'll skip MSR restoration
        // In production, this would restore all MSRs
        Ok(())
    }
}

fn configure_sregs(sregs: &mut kvm_sregs) {
    // Configure segment registers for 64-bit mode
    sregs.cs.base = 0;
    sregs.cs.limit = 0xffffffff;
    sregs.cs.g = 1;
    
    sregs.ds.base = 0;
    sregs.ds.limit = 0xffffffff;
    sregs.ds.g = 1;
    
    sregs.es = sregs.ds;
    sregs.fs = sregs.ds;
    sregs.gs = sregs.ds;
    sregs.ss = sregs.ds;
    
    // Set up control registers for 64-bit mode
    sregs.cr0 = 0x80050033;  // Enable paging, protected mode
    sregs.cr3 = 0;  // Will be set by kernel
    sregs.cr4 = 0x20;  // Enable PAE
    sregs.efer = 0x500;  // Enable long mode
}

fn configure_regs(regs: &mut kvm_regs) {
    // Initial register state
    regs.rip = 0x100000;  // Kernel entry point (will be overridden by loader)
    regs.rsp = 0;  // Will be set by kernel
    regs.rflags = 0x2;  // Reserved bit must be set
}