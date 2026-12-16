#!/usr/bin/env bash
# Session brief: the only context a session starts with. Keep the output ~40 lines.
# Injected by the SessionStart hook (also after /clear and after compaction).
set -u
cd "$(dirname "$0")/../.." || exit 0

echo "=== Session brief ==="
echo
sed -n '1,30p' work/STATE.md
echo
echo "--- Git ---"
git log --oneline -5 2>/dev/null || true
changes=$(git status --short 2>/dev/null | head -15)
if [ -n "$changes" ]; then
  echo "Uncommitted changes (possibly an interrupted session — check before continuing):"
  echo "$changes"
fi
echo
echo "Routine: flow status → ./init.sh → one change (flow start, or a small fix on main) → verify → docs → flow finish. Docs map: docs/INDEX.md."
