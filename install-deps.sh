#!/bin/sh
# install-deps.sh: Rust toolchain setup for diff-detective

set -e

# Install Rust if not present
if ! command -v rustup >/dev/null 2>&1; then
    echo "[install-deps] Installing Rust toolchain..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    . "$HOME/.cargo/env"
else
    echo "[install-deps] Rust already installed."
fi

# Ensure cargo is available in current shell
. "$HOME/.cargo/env" 2>/dev/null || true

# Verify
echo "[install-deps] rustc: $(rustc --version)"
echo "[install-deps] cargo: $(cargo --version)"

# Install project dependencies
echo "[install-deps] Building project..."
cargo build

echo "[install-deps] Done."
