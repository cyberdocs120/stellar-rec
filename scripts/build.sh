#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

echo "Building all Soroban contracts for wasm32-unknown-unknown (release)..."
cargo build --target wasm32-unknown-unknown --release --locked \
  -p rec-token \
  -p oracle-handler \
  -p marketplace \
  -p retirement

WASM_DIR="$ROOT_DIR/target/wasm32-unknown-unknown/release"
for crate in rec_token oracle_handler marketplace retirement; do
  wasm_path="$WASM_DIR/${crate}.wasm"
  if [[ ! -f "$wasm_path" ]]; then
    echo "ERROR: Missing expected WASM artifact: $wasm_path" >&2
    exit 1
  fi
  if command -v stellar >/dev/null 2>&1; then
    stellar contract build --manifest-path "$ROOT_DIR/Cargo.toml" >/dev/null 2>&1 || true
  fi
  size_bytes=$(wc -c < "$wasm_path")
  echo "  ✓ ${crate}.wasm (${size_bytes} bytes)"
done

echo "All contract WASM artifacts built successfully."
