#!/usr/bin/env bash
# Stop hook. Blocks the end of a turn (exit 2, message on stderr) when:
#   - code changed but work/STATE.md wasn't updated, or
#   - vault model code changed but docs/vault-format/ wasn't, or
#   - checks fail after code changes.
# Runs at most once per stop: if Claude is already continuing because of this hook, it passes.
set -u
input=$(cat)
if echo "$input" | jq -e '.stop_hook_active == true' >/dev/null 2>&1; then exit 0; fi

cd "$(dirname "$0")/../.." || exit 0
changed=$(git status --porcelain 2>/dev/null | awk '{print $NF}')
[ -z "$changed" ] && exit 0

code=$(echo "$changed" | grep -E '^(src|src-tauri|crates|templates|fixtures)/' || true)
[ -z "$code" ] && exit 0

problems=()
if ! echo "$changed" | grep -qx 'work/STATE.md'; then
  problems+=("Code changed but work/STATE.md was not updated. Rewrite Now/Next (and notes.md if you learned something).")
fi
if echo "$code" | grep -qE '^crates/core/src/(vault|model)/' && ! echo "$changed" | grep -q '^docs/vault-format/'; then
  problems+=("Vault/model code changed but docs/vault-format/ did not. Update the contract, or say in STATE.md why it isn't affected.")
fi
if ! out=$(scripts/agent/check.sh 2>&1); then
  problems+=("Checks fail:"$'\n'"$(echo "$out" | tail -25)")
fi

if [ ${#problems[@]} -gt 0 ]; then
  printf '%s\n\n' "${problems[@]}" >&2
  exit 2
fi
exit 0
