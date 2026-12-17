#!/usr/bin/env bash
# Fast checks. Runs only what exists, so it works before and after the app is scaffolded.
set -euo pipefail
# Rust installed via rustup may not be on PATH in hook shells.
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cd "$(dirname "$0")/../.."

step() { echo "▸ $*"; }

step "JSON files parse"
jq empty work/features.json .claude/settings.json

step "project flow"
tools/flow/bin/flow check

step "repo test rules"
scripts/agent/test-rules.sh

if [ -f Cargo.toml ]; then
  [ -x scripts/trim-cache.sh ] && scripts/trim-cache.sh
  step "rust: fmt, clippy, test"
  # One command a line: under set -e, a failure before the last of an && chain doesn't stop it.
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --quiet -- -D warnings
  cargo test --workspace --quiet
fi

if [ -f package.json ]; then
  step "ui: check, lint, test"
  pnpm run --if-present check
  pnpm run --if-present lint
  pnpm run --if-present test
fi

echo "✓ checks passed"
