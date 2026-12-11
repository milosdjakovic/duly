#!/usr/bin/env bash
# PostToolUse hook: format the single file that was just edited. Never blocks.
set -u
file=$(jq -r '.tool_input.file_path // empty' 2>/dev/null)
[ -z "$file" ] || [ ! -f "$file" ] && exit 0
root="$(cd "$(dirname "$0")/../.." && pwd)"

case "$file" in
  *.rs)
    command -v rustfmt >/dev/null && rustfmt --edition 2021 "$file" >/dev/null 2>&1 ;;
  *.svelte|*.ts|*.js|*.css|*.json)
    [ -x "$root/node_modules/.bin/prettier" ] && "$root/node_modules/.bin/prettier" --write --log-level silent "$file" ;;
esac
exit 0
