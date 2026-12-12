#!/usr/bin/env bash
# Repo rules that tools don't check. Rules: docs/architecture/testing.md. Run by check.sh.
# Prints every violation, then exits 1 if there were any.
set -uo pipefail
cd "$(dirname "$0")/../.."

fail=0
bad() { echo "  ✗ $*"; fail=1; }

# All Rust code (the workspace: crates/ and the desktop shell); the core alone for vault rules.
rust_src=(crates src-tauri/src)
core_src=crates/core/src
ui_tests=$(find src -name '*.test.ts' -not -path '*/vendor/*' 2>/dev/null)

# 1. Every `auto` scenario has a test, and every test names a scenario that exists.
scenarios=$(grep -hoE '^### [A-Z]+-[0-9]+ .*· auto' docs/product/behaviour/*.md 2>/dev/null | awk '{print $2}' | sort -u)
known=$(grep -hoE '^### [A-Z]+-[0-9]+' docs/product/behaviour/*.md 2>/dev/null | awk '{print $2}' | sort -u)
tagged=$(grep -rhoE 'scenario: [A-Z]+-[0-9]+' "${rust_src[@]}" $ui_tests 2>/dev/null | awk '{print $2}' | sort -u)
for id in $scenarios; do
  grep -qx "$id" <<<"$tagged" || bad "scenario $id is 'auto' but no test has '// scenario: $id'"
done
for id in $tagged; do
  grep -qx "$id" <<<"$known" || bad "a test names scenario $id, which isn't in docs/product/behaviour/"
done

# 2. No focused or silently skipped tests.
for f in $ui_tests; do
  grep -nE '\b(it|test|describe)\.only\(' "$f" | sed "s|^|$f:|" | while read -r l; do echo "  ✗ focused test: $l"; done
  grep -nE '\b(it|test|describe)\.(skip|todo)\(' "$f" | grep -v '// skip:' | sed "s|^|$f:|" \
    | while read -r l; do echo "  ✗ skipped test without '// skip: <reason>': $l"; done
done
grep -qE '\b(it|test|describe)\.only\(' $ui_tests 2>/dev/null && fail=1
for f in $ui_tests; do grep -E '\b(it|test|describe)\.(skip|todo)\(' "$f" | grep -qv '// skip:' && fail=1; done
grep -rnE '#\[ignore\]' "${rust_src[@]}" | while read -r l; do echo "  ✗ #[ignore] without a reason (use #[ignore = \"why\"]): $l"; done
grep -rqE '#\[ignore\]' "${rust_src[@]}" && fail=1

# 3. Every vault model struct carries unknown keys (decision 0013).
structs=$(for f in "$core_src"/model/*.rs; do
  [ "$(basename "$f")" = extra.rs ] || [ "$(basename "$f")" = mod.rs ] && continue
  awk -v f="$f" '
    /^pub struct [A-Za-z]+ \{/ { name=$3; has=0; inside=1; next }
    inside && /pub extra: Extra/ { has=1 }
    inside && /^\}/ { if (!has) print "  ✗ " f ": struct " name " has no `pub extra: Extra` (decision 0013)"; inside=0 }
  ' "$f"
done)
[ -n "$structs" ] && { echo "$structs"; fail=1; }

# 4. Vault files are written only by the vault layer (atomic writes).
writes=$(grep -rnE '(fs::write|File::create|OpenOptions::new|File::options)\(' "${rust_src[@]}" \
  | grep -v "^$core_src/vault/file.rs:" | grep -v '/tests.rs:' | grep -v 'allow-direct-write')
if [ -n "$writes" ]; then
  echo "$writes" | sed 's/^/  ✗ direct file write outside vault\/file.rs (mark test-only lines with \/\/ allow-direct-write): /'
  fail=1
fi

# 5. Fixtures are fictional: no real-looking mail domains or IBAN check digits other than 00.
leaks=$(grep -rnE '@(gmail|yahoo|outlook|hotmail|icloud)\.|\b[A-Z]{2}[1-9][0-9] ?[0-9]{4}' fixtures 2>/dev/null)
if [ -n "$leaks" ]; then
  echo "$leaks" | sed 's/^/  ✗ fixture looks like real data (use example.com and XX00 IBANs): /'
  fail=1
fi

# 6. Rules files don't name the product (it may change): the name lives in docs/product/ and config.
name=$(jq -r '.productName // empty' src-tauri/tauri.conf.json 2>/dev/null)
if [ -n "$name" ]; then
  named=$(grep -rnw "$name" AGENTS.md CLAUDE.md src/AGENTS.md src-tauri/AGENTS.md crates/AGENTS.md .agents .claude/settings.json .claude/commands .claude/agents scripts/agent \
    docs/architecture/testing.md docs/product/behaviour work/features/TEMPLATE.md 2>/dev/null)
  if [ -n "$named" ]; then
    echo "$named" | sed "s/^/  ✗ rules file names the product \"$name\" (say 'the app'): /"
    fail=1
  fi
fi

# 7. Tool-specific files stay thin pointers to .agents/ (AGENTS.md is the source of truth).
for f in .claude/commands/*.md .claude/agents/*.md; do
  [ -e "$f" ] || continue
  target=$(grep -oE '\.agents/[a-z]+/[a-z-]+\.md' "$f" | head -1)
  if [ -z "$target" ] || [ ! -f "$target" ]; then bad "$f must point to an existing file in .agents/"; fi
  [ "$(wc -l < "$f")" -le 8 ] || bad "$f is more than a pointer: move its content to .agents/"
done
for f in CLAUDE.md src/CLAUDE.md src-tauri/CLAUDE.md crates/CLAUDE.md; do
  [ -e "$f" ] && ! grep -qx '@AGENTS.md' "$f" && bad "$f must import AGENTS.md (@AGENTS.md)"
done
[ -L .claude/skills ] || bad ".claude/skills must be a link to ../.agents/skills"

[ $fail -eq 0 ] && echo "  test rules ok"
exit $fail
