use std::fs::File;
use std::io::Read;
use std::path::Path;

use crypto::{decrypt_data, derive_key};
use vm_core::{Vm, vm::VmSnapshot};

use crate::format::EncryptedSnapshot;
use crate::{Error, Result};

pub fn restore_snapshot(snapshot_path: &Path, password: &str) -> Result<Vm> {
    log::info!("Starting snapshot restoration from {:?}", snapshot_path);
    
    // Read encrypted snapshot from file
    log::debug!("Reading encrypted snapshot file");
    let mut file = File::open(snapshot_path)?;
    let mut container_data = Vec::new();
    file.read_to_end(&mut container_data)?;
    
    // Deserialize container
    log::debug!("Deserializing snapshot container");
    let encrypted_snapshot: EncryptedSnapshot = bincode::deserialize(&container_data)?;
    
    // Validate snapshot format
    encrypted_snapshot.validate()?;
    
    // Derive decryption key
    log::debug!("Deriving decryption key");
    let key = derive_key(password, &encrypted_snapshot.salt)?;
    
    // Decrypt data
    log::debug!("Decrypting snapshot data");
    let decrypted_data = decrypt_data(
        &encrypted_snapshot.encrypted_data,
        &key,
        &encrypted_snapshot.tweak,
    )?;
    
    // Clear sensitive data
    drop(key);
    drop(encrypted_snapshot);
    
    // Deserialize VM snapshot
    log::debug!("Deserializing VM snapshot");
    let vm_snapshot: VmSnapshot = bincode::deserialize(&decrypted_data)?;
    
    // Clear decrypted data from memory
    drop(decrypted_data);
    
    // Log snapshot metadata
    log::info!(
        "Snapshot timestamp: {}",
        vm_snapshot.timestamp
    );
    log::info!(
        "VM configuration: {} MB RAM, {} vCPUs",
        vm_snapshot.config.memory_size_mb,
        vm_snapshot.config.vcpu_count
    );
    
    // Restore VM from snapshot
    log::debug!("Restoring VM from snapshot");
    let vm = Vm::restore(&vm_snapshot)?;
    
    log::info!("Snapshot restored successfully");
    
    Ok(vm)
}