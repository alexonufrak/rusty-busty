# Snapshot Format Specification

## Overview

Rusty-Busty snapshots capture the complete state of a virtual machine at a specific point in time. The format is designed for:
- **Security**: Strong encryption with authenticated key derivation
- **Performance**: Efficient serialization and parallel processing
- **Portability**: Machine-independent format for cross-system restore
- **Integrity**: Checksums and version tracking

## File Structure

A snapshot file consists of two layers:

```
┌──────────────────────────────┐
│     Encrypted Container      │
├──────────────────────────────┤
│ Magic Number (8 bytes)       │ "RUSTSNAP"
├──────────────────────────────┤
│ Version (4 bytes)            │ Format version (currently 1)
├──────────────────────────────┤
│ Salt (32 bytes)              │ Argon2 salt
├──────────────────────────────┤
│ Nonce (16 bytes)             │ AES-XTS initialization
├──────────────────────────────┤
│ Encrypted Payload Length     │ 
│ (8 bytes)                    │ Size of encrypted data
├──────────────────────────────┤
│                              │
│   Encrypted Payload          │ AES-256-XTS encrypted
│   (variable length)          │ snapshot data
│                              │
└──────────────────────────────┘
```

## Encrypted Payload Structure

Once decrypted, the payload contains:

```
┌──────────────────────────────┐
│      Snapshot Header         │
├──────────────────────────────┤
│ Snapshot Version (4 bytes)   │ Data format version
├──────────────────────────────┤
│ Timestamp (8 bytes)          │ Unix timestamp (nanoseconds)
├──────────────────────────────┤
│ VM Configuration             │ Serialized VMConfig
├──────────────────────────────┤
│ Memory Regions               │ Guest memory contents
├──────────────────────────────┤
│ vCPU States                  │ CPU registers and state
├──────────────────────────────┤
│ Device States                │ Virtio device state
├──────────────────────────────┤
│ Checksum (32 bytes)          │ SHA-256 of all above
└──────────────────────────────┘
```

## Detailed Component Formats

### VM Configuration
```rust
struct VMConfig {
    memory_size: u64,        // Guest memory size (2GB)
    vcpu_count: u8,          // Number of vCPUs (2)
    kernel_path: String,     // Original kernel path
    disk_path: String,       // Original disk path
    boot_args: String,       // Kernel command line
}
```

### Memory Regions
```rust
struct MemoryRegion {
    guest_addr: u64,         // Guest physical address
    size: u64,               // Region size
    data: Vec<u8>,           // Memory contents
    flags: u32,              // Memory flags (RWX)
}
```

For a 2GB VM, typically contains:
- Main RAM: 0x0 - 0x80000000 (2GB)

### vCPU States
```rust
struct VCpuState {
    id: u32,                 // vCPU ID (0 or 1)
    regs: kvm_regs,          // General purpose registers
    sregs: kvm_sregs,        // Special registers
    fpu: kvm_fpu,            // FPU state
    lapic: kvm_lapic_state,  // Local APIC state
    mp_state: kvm_mp_state,  // Multiprocessor state
    
    // x86_64 specific
    xcrs: kvm_xcrs,          // Extended control registers
    xsave: kvm_xsave,        // Extended state
    msrs: Vec<kvm_msr_entry>, // Model-specific registers
}
```

### Device States
```rust
struct DeviceState {
    device_type: String,     // "virtio-blk"
    device_id: u32,          // Device identifier
    state_data: Vec<u8>,     // Serialized device state
}

struct VirtioBlockState {
    capacity: u64,           // Disk capacity
    queue_state: QueueState, // Virtio queue state
    config_space: Vec<u8>,   // Device configuration
}
```

## Encryption Details

### Key Derivation
- **Algorithm**: Argon2id
- **Parameters**:
  - Memory: 64MB
  - Iterations: 2
  - Parallelism: 4
  - Salt: 32 bytes (random)
  - Output: 32 bytes (256-bit key)

### Encryption
- **Algorithm**: AES-256-XTS
- **Key Size**: 256 bits (derived from password)
- **Sector Size**: 4096 bytes
- **Mode**: XTS for disk encryption suitability

## Serialization

All structured data is serialized using bincode with these settings:
- Little-endian byte order
- Fixed integer encoding
- No size limits
- Version 1 compatibility

## Size Estimates

For a typical 2GB VM snapshot:

| Component | Approximate Size |
|-----------|-----------------|
| Header | 256 bytes |
| VM Config | 512 bytes |
| Memory (2GB) | 2,147,483,648 bytes |
| vCPU States (2) | 16 KB |
| Device State | 4 KB |
| **Total (uncompressed)** | **~2.15 GB** |
| **Encrypted overhead** | **< 1%** |

## Version History

### Version 1 (Current)
- Initial format
- Full memory snapshots only
- AES-256-XTS encryption
- Single VM support

### Future Versions (Planned)
- Version 2: Incremental snapshots
- Version 3: Compression support
- Version 4: Multi-VM snapshots

## Error Handling

Snapshot operations may fail with these error codes:

| Code | Description |
|------|-------------|
| 0x01 | Invalid magic number |
| 0x02 | Unsupported version |
| 0x03 | Decryption failed |
| 0x04 | Checksum mismatch |
| 0x05 | Corrupted data |
| 0x06 | Incompatible VM config |

## Security Considerations

1. **Password Strength**: Minimum 12 characters recommended
2. **Salt Uniqueness**: New random salt for each snapshot
3. **Memory Clearing**: Decrypted data cleared after use
4. **File Permissions**: Snapshots created with 0600 (owner only)

## Implementation Notes

### Writing a Snapshot
1. Pause VM
2. Collect VM state into structures
3. Serialize with bincode
4. Calculate SHA-256 checksum
5. Generate random salt
6. Derive key with Argon2
7. Encrypt with AES-256-XTS
8. Write container to file
9. Resume VM

### Reading a Snapshot
1. Read and validate magic number
2. Extract salt and nonce
3. Derive key from password
4. Decrypt payload
5. Verify checksum
6. Deserialize structures
7. Validate compatibility
8. Restore VM state

## Compatibility

- Snapshots are portable between machines with same CPU architecture
- Guest kernel/disk paths are informational only
- Memory layout must match original VM configuration
- CPU features must be compatible (subset allowed)