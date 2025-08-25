# Implementation Notes

## Project Status

This MVP implementation of rusty-busty provides a foundational KVM-based VM with encrypted snapshot capabilities. The system is designed to handle potentially hostile guest VMs without requiring any guest cooperation.

## What's Implemented

### Core Features
- ✅ KVM-based VM creation and management
- ✅ 2GB RAM, 2 vCPU configuration  
- ✅ Full memory and CPU state snapshots
- ✅ AES-256-XTS encryption with Argon2 key derivation
- ✅ Password-based snapshot protection
- ✅ Cross-machine snapshot portability
- ✅ Modular architecture using rust-vmm crates

### Modules
1. **vm-core**: VM lifecycle management, memory, vCPU, and device handling
2. **crypto**: Encryption and key derivation functions
3. **snapshot**: Snapshot capture and restoration logic
4. **cli**: Command-line interface for user interaction

## Build Instructions

1. **Install Rust** (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Build the project**:
   ```bash
   cd rusty-busty
   ./build.sh
   ```

3. **Run tests**:
   ```bash
   cargo test
   ```

## Usage Examples

### Basic VM Creation
```bash
./target/release/rusty-busty create \
    --kernel /path/to/vmlinux \
    --memory 2048 \
    --vcpus 2
```

### Snapshot Operations
```bash
# Take snapshot
./target/release/rusty-busty snapshot \
    --output vm-snapshot.bin \
    --password "SecurePassword123!"

# Restore from snapshot
./target/release/rusty-busty restore \
    --snapshot vm-snapshot.bin \
    --password "SecurePassword123!" \
    --run
```

## Key Design Decisions

### Performance Optimizations
- **AES-XTS over AES-GCM**: Chosen for speed in disk encryption scenarios
- **Full snapshots**: Simpler implementation, faster restore times
- **Binary serialization**: Using bincode for minimal overhead
- **Sector-based encryption**: 4KB sectors for efficient processing

### Security Considerations
- **No guest agent**: All operations performed from host side
- **Strong KDF**: Argon2id with 64MB memory cost prevents GPU attacks
- **Random salts**: Unique per snapshot to prevent rainbow tables
- **Memory clearing**: Sensitive data zeroed after use

## Known Limitations

### Current MVP Limitations
1. **No live migration**: VM must be paused for snapshots
2. **Basic device support**: Only virtio-blk implemented
3. **No network/graphics**: Headless operation only
4. **Single VM**: No multi-VM management yet
5. **Test kernel required**: Needs actual Linux kernel image to run

### Future Enhancements
- Incremental snapshots for storage efficiency
- Live snapshot capability without pausing VM
- Network device support (virtio-net)
- Graphics support for desktop VMs
- Cloud storage integration for snapshots
- Multi-VM orchestration

## Testing Recommendations

### Unit Tests
```bash
cargo test --package crypto
cargo test --package vm-core
cargo test --package snapshot
```

### Integration Tests
```bash
cargo test --test integration_test
```

### Manual Testing
1. Download a minimal Linux kernel (e.g., from kernel.org)
2. Create a small disk image:
   ```bash
   dd if=/dev/zero of=disk.img bs=1M count=100
   mkfs.ext4 disk.img
   ```
3. Test VM creation and snapshot/restore cycle

## Troubleshooting

### Common Issues

1. **KVM not available**:
   - Ensure virtualization is enabled in BIOS
   - Check KVM module is loaded: `lsmod | grep kvm`
   - Verify /dev/kvm exists and is accessible

2. **Permission denied on /dev/kvm**:
   ```bash
   sudo usermod -aG kvm $USER
   # Log out and back in
   ```

3. **Build failures**:
   - Ensure Rust 1.75+ is installed
   - Update dependencies: `cargo update`
   - Clean build: `cargo clean && cargo build`

## Development Notes

### Code Structure
- Each module has its own error types using `thiserror`
- Consistent Result<T> pattern throughout
- Minimal unsafe code (only in KVM interactions)
- Comprehensive logging using `log` crate

### Testing Strategy
- Unit tests for crypto operations
- Integration tests for snapshot round-trips
- Manual testing with real kernel images
- Stress testing with large memory snapshots

## Performance Metrics (Expected)

- **Snapshot time**: ~1-2 seconds for 2GB VM
- **Restore time**: ~1-2 seconds for 2GB VM
- **Encryption overhead**: <5% for large snapshots
- **Memory overhead**: ~100MB for VMM itself

## Security Audit Checklist

- [x] No sensitive data in logs
- [x] Constant-time password verification
- [x] Secure random number generation
- [x] Memory zeroization for secrets
- [x] File permissions (0600) for snapshots
- [x] Input validation for all user inputs
- [x] No unsafe code in security paths

## References

- [rust-vmm Project](https://github.com/rust-vmm)
- [KVM API Documentation](https://www.kernel.org/doc/Documentation/virtual/kvm/api.txt)
- [AES-XTS Specification](https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication800-38e.pdf)
- [Argon2 RFC](https://www.rfc-editor.org/rfc/rfc9106.html)