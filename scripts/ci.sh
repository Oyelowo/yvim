#!/usr/bin/env bash
set -euo pipefail

# YVIM CI script
# Runs the standard validation suite used before merging changes.

cd "$(dirname "$0")/.."

echo "==> cargo fmt --check"
cargo fmt -- --check

echo "==> cargo clippy --workspace -- -D warnings"
cargo clippy --workspace -- -D warnings

echo "==> cargo check --workspace"
cargo check --workspace

echo "==> cargo test --workspace"
cargo test --workspace

echo "==> cargo doc --workspace --no-deps"
cargo doc --workspace --no-deps

echo "==> CI passed"
