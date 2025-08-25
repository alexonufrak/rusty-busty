#!/bin/bash

# Build script for rusty-busty VM with encrypted snapshots

set -e

echo "Building rusty-busty..."

# Check for Rust installation
if ! command -v cargo &> /dev/null; then
    echo "Error: Rust is not installed."
    echo "Please install Rust from https://rustup.rs/"
    exit 1
fi

# Check for KVM support
if [ ! -e /dev/kvm ]; then
    echo "Warning: /dev/kvm not found. KVM support is required to run VMs."
    echo "Please ensure KVM is enabled in your system."
fi

# Build the project
echo "Building in release mode..."
cargo build --release

# Run tests
echo "Running tests..."
cargo test

echo "Build complete!"
echo "Binary available at: target/release/rusty-busty"
echo ""
echo "Example usage:"
echo "  ./target/release/rusty-busty create --kernel /path/to/vmlinux --memory 2048 --vcpus 2"
echo "  ./target/release/rusty-busty snapshot --output snapshot.bin --password yourpassword"
echo "  ./target/release/rusty-busty restore --snapshot snapshot.bin --password yourpassword --run"