#!/usr/bin/env bash
# One command to get a working state: check tools, install deps, build, run checks.
set -euo pipefail
# Rust installed via rustup may not be on PATH in hook shells.
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cd "$(dirname "$0")"

missing=()
for t in git jq node pnpm; do command -v "$t" >/dev/null || missing+=("$t"); done
if [ -f src-tauri/Cargo.toml ] && ! command -v cargo >/dev/null; then missing+=("cargo (rustup)"); fi

if [ ${#missing[@]} -gt 0 ]; then
  echo "✗ Missing tools: ${missing[*]}"
  echo "  Rust: https://rustup.rs · pnpm: corepack enable · jq: brew install jq"
  exit 1
fi
command -v cargo >/dev/null || echo "! Rust not installed yet (needed from F002): https://rustup.rs"

if [ -f package.json ]; then
  echo "▸ pnpm install"
  pnpm install --frozen-lockfile 2>/dev/null || pnpm install
fi
if [ -f src-tauri/Cargo.toml ]; then
  echo "▸ cargo build"
  (cd src-tauri && cargo build --quiet)
fi

scripts/agent/check.sh
echo "✓ init ok"
