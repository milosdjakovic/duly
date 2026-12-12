#!/usr/bin/env bash
# Builds and runs the standalone `duly` (F047) in its own build folder: in src-tauri/target it would
# overwrite the app's `Duly` (one file on macOS). Usage: scripts/duly.sh [--release] [duly args]
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
profile=debug flag=()
if [ "${1:-}" = "--release" ]; then profile=release flag=(--release); shift; fi
export CARGO_TARGET_DIR="$PWD/src-tauri/target/standalone"
cargo build --quiet -p duly-cli --features standalone ${flag[@]+"${flag[@]}"}
exec "$CARGO_TARGET_DIR/$profile/duly" "$@"
