#!/bin/bash
# Setup script for kb-pipeline-server development environment

set -e

echo "=== KB Pipeline Server Development Setup ==="
echo

# Check if Rust is installed
if command -v rustc &> /dev/null; then
    echo "Rust is already installed:"
    rustc --version
    cargo --version
else
    echo "Installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

    # Source the environment
    source "$HOME/.cargo/env"

    echo "Rust installed successfully:"
    rustc --version
    cargo --version
fi

echo
echo "=== Building project ==="
cargo build

echo
echo "=== Running tests ==="
cargo test

echo
echo "=== Setup complete! ==="
echo
echo "To run the server:"
echo "  cargo run"
echo
echo "To build release binary:"
echo "  cargo build --release"
echo "  The binary will be at: target/release/kb-pipeline-server"
