use std::fs::File;
use std::io::Write;
use std::path::Path;

use crypto::{derive_key, encrypt_data, generate_salt};
use vm_core::Vm;

use crate::format::EncryptedSnapshot;
use crate::{Error, Result};

pub fn capture_snapshot(vm: &mut Vm, password: &str, output_path: &Path) -> Result<()> {
    log::info!("Starting snapshot capture");
    
    // Capture VM state
    log::debug!("Capturing VM state");
    let vm_snapshot = vm.snapshot()?;
    
    // Serialize snapshot data
    log::debug!("Serializing snapshot data");
    let serialized = bincode::serialize(&vm_snapshot)?;
    log::info!("Snapshot size (unencrypted): {} bytes", serialized.len());
    
    // Generate salt and derive key
    log::debug!("Generating encryption key");
    let salt = generate_salt();
    let key = derive_key(password, &salt)?;
    
    // Encrypt data
    log::debug!("Encrypting snapshot data");
    let (encrypted_data, tweak) = encrypt_data(&serialized, &key)?;
    
    // Clear sensitive data from memory
    drop(serialized);
    drop(key);
    
    // Create encrypted snapshot container
    let encrypted_snapshot = EncryptedSnapshot::new(salt, tweak, encrypted_data);
    
    // Write to file
    log::debug!("Writing encrypted snapshot to {:?}", output_path);
    let mut file = File::create(output_path)?;
    let container_data = bincode::serialize(&encrypted_snapshot)?;
    file.write_all(&container_data)?;
    file.sync_all()?;
    
    // Set restrictive permissions (Unix only)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = file.metadata()?.permissions();
        perms.set_mode(0o600);  // Owner read/write only
        std::fs::set_permissions(output_path, perms)?;
    }
    
    log::info!(
        "Snapshot saved successfully: {} bytes (encrypted)",
        container_data.len()
    );
    
    Ok(())
}