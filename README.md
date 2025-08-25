# Rusty-Busty

A lightweight virtual machine monitor (VMM) with encrypted snapshot capabilities, built in Rust using the rust-vmm ecosystem.

## Features

- **KVM-based virtualization** for x86_64 Linux guests
- **Full VM snapshots** capturing memory, CPU state, and device state
- **Strong encryption** using AES-256-XTS with Argon2 key derivation
- **Hostile guest support** - no guest cooperation required
- **Cross-machine portability** - restore snapshots on different hosts
- **Performance-focused** design with minimal overhead

## Requirements

- Linux with KVM support
- Intel VT-x or AMD-V CPU extensions
- Rust 1.75+
- 4GB+ RAM

## Building

```bash
cd rusty-busty
cargo build --release
```

## Usage

### Create and Run a VM

```bash
./target/release/rusty-busty create \
    --kernel /path/to/vmlinux \
    --disk /path/to/disk.img \
    --memory 2048 \
    --vcpus 2
```

### Take a Snapshot

```bash
./target/release/rusty-busty snapshot \
    --output snapshot.bin \
    --password "your-secure-password"
```

### Restore from Snapshot

```bash
./target/release/rusty-busty restore \
    --snapshot snapshot.bin \
    --password "your-secure-password" \
    --run
```

## Architecture

The project is organized into modular crates:

- **vm-core**: Core VM management using rust-vmm
- **crypto**: Encryption and key derivation
- **snapshot**: Snapshot capture and restoration
- **cli**: Command-line interface

See `docs/architecture.md` for detailed architecture information.

## Security

- Snapshots are encrypted with AES-256-XTS
- Password-based key derivation using Argon2id
- No trust in guest OS - all operations from host
- See `docs/security.md` for security details

## Testing

Run the test suite:

```bash
cargo test
```

## Limitations (MVP)

- Basic device support (virtio-blk only)
- No live migration
- No graphics/network support
- Single VM at a time

## Documentation

- [Architecture](docs/architecture.md)
- [Snapshot Format](docs/snapshot-format.md)
- [Security](docs/security.md)

## License

MIT