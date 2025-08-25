# Rusty-Busty Architecture

## Overview

Rusty-Busty is a lightweight virtual machine monitor (VMM) built in Rust that provides secure, encrypted snapshots of running VMs. It's designed specifically for x86_64 Linux guests on KVM, prioritizing performance and security for potentially hostile guest environments.

## System Architecture

```
┌──────────────────────────────────────────────────────────┐
│                    User Space                            │
├──────────────────────────────────────────────────────────┤
│                  rusty-busty CLI                         │
│  ┌──────────┬──────────┬──────────┬──────────┐         │
│  │ create   │ snapshot │ restore  │ list     │         │
│  └──────────┴──────────┴──────────┴──────────┘         │
├──────────────────────────────────────────────────────────┤
│                   Core Components                        │
│  ┌──────────────────────────────────────────────┐      │
│  │              VM Core Module                   │      │
│  │  ┌─────────┬──────────┬──────────┐          │      │
│  │  │ Memory  │  vCPU    │ Devices  │          │      │
│  │  │ Manager │ Manager  │ (virtio) │          │      │
│  │  └─────────┴──────────┴──────────┘          │      │
│  └──────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────┐      │
│  │           Snapshot Module                     │      │
│  │  ┌─────────┬──────────┬──────────┐          │      │
│  │  │ Capture │ Restore  │ Format   │          │      │
│  │  └─────────┴──────────┴──────────┘          │      │
│  └──────────────────────────────────────────────┘      │
│  ┌──────────────────────────────────────────────┐      │
│  │            Crypto Module                      │      │
│  │  ┌─────────┬──────────┬──────────┐          │      │
│  │  │ AES-XTS │ Argon2   │ RNG      │          │      │
│  │  └─────────┴──────────┴──────────┘          │      │
│  └──────────────────────────────────────────────┘      │
├──────────────────────────────────────────────────────────┤
│                  rust-vmm Crates                         │
│  kvm-ioctls, kvm-bindings, vm-memory, linux-loader      │
├──────────────────────────────────────────────────────────┤
│                    Kernel Space                          │
│                      KVM Module                          │
└──────────────────────────────────────────────────────────┘
```

## Component Responsibilities

### VM Core Module
Manages the lifecycle of virtual machines:
- **Memory Manager**: Allocates and manages guest physical memory (2GB)
- **vCPU Manager**: Creates and controls virtual CPUs (2 vCPUs)
- **Device Manager**: Minimal device emulation (virtio-blk for disk)

### Snapshot Module
Handles VM state capture and restoration:
- **Capture**: Freezes VM and extracts complete state
- **Restore**: Rebuilds VM from snapshot data
- **Format**: Defines binary format for snapshots

### Crypto Module
Provides encryption services:
- **AES-256-XTS**: Fast symmetric encryption for snapshot data
- **Argon2id**: Password-based key derivation
- **RNG**: Secure random number generation for salts/nonces

### CLI Module
User interface for VM operations:
- Command parsing and validation
- Error reporting
- Progress indication

## Data Flow

### VM Creation Flow
1. User invokes `rusty-busty create` with kernel and disk paths
2. CLI parses arguments and calls VM Core
3. VM Core:
   - Opens `/dev/kvm` and creates VM
   - Allocates 2GB guest memory
   - Creates 2 vCPUs
   - Loads kernel into memory
   - Attaches virtio-blk device
   - Starts vCPU threads

### Snapshot Flow
1. User invokes `rusty-busty snapshot` with password
2. CLI calls Snapshot module
3. Snapshot module:
   - Pauses all vCPUs
   - Reads memory regions (2GB)
   - Captures vCPU states (registers, etc.)
   - Serializes device states
4. Crypto module:
   - Derives key from password using Argon2
   - Encrypts snapshot data with AES-256-XTS
5. Writes encrypted snapshot to disk

### Restore Flow
1. User invokes `rusty-busty restore` with snapshot file and password
2. CLI calls Snapshot module
3. Crypto module:
   - Derives key from password
   - Decrypts snapshot data
4. Snapshot module deserializes data
5. VM Core recreates VM with saved state
6. VM resumes execution

## Security Model

### Threat Model
- **Hostile Guest**: Guest OS may attempt to escape or corrupt host
- **Snapshot Theft**: Attackers may obtain snapshot files
- **Memory Disclosure**: Sensitive data in VM memory

### Mitigations
- **No Guest Cooperation**: All operations performed from host
- **Strong Encryption**: AES-256-XTS with Argon2 key derivation
- **Memory Isolation**: KVM provides hardware-enforced isolation
- **Minimal Attack Surface**: Limited device emulation

## Performance Considerations

### Optimizations
- **Direct Memory Access**: Memory-mapped I/O for snapshots
- **Parallel Processing**: Multi-threaded encryption for large memory regions
- **Zero-Copy Operations**: Minimize data copying where possible
- **Efficient Serialization**: Binary format (bincode) instead of JSON

### Trade-offs
- **Full Snapshots**: Simpler but larger than incremental
- **VM Freeze**: Required for consistency but causes brief pause
- **Encryption Overhead**: Security over raw performance

## Extensibility

The modular design allows for future enhancements:
- Additional device support (network, graphics)
- Incremental snapshots
- Live migration
- Cloud storage backends
- Multiple VM management

## Dependencies

### External Crates
- **rust-vmm ecosystem**: Production-tested virtualization components
- **Standard crypto**: Well-audited encryption libraries
- **Minimal dependencies**: Reduced attack surface

### System Requirements
- Linux kernel with KVM support
- Intel VT-x or AMD-V CPU extensions
- 4GB+ RAM (2GB for VM + overhead)
- Rust 1.75+