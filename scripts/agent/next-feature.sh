#!/usr/bin/env bash
# Prints the feature to work on (in_progress first, then the first todo) and a status summary.
# Use this instead of reading all of work/features.json.
set -euo pipefail
cd "$(dirname "$0")/../.."
f=work/features.json

jq -r '
  (.features | map(select(.status == "in_progress")) + map(select(.status == "todo")))[0]
  // empty
  | "\(.id) [\(.status)] \(.title)\n"
    + "spec: \(.spec // "none yet — write it with /feature")\n"
    + "verify:\n" + (.verify | map("  - " + .) | join("\n"))
' "$f"

jq -r '.features | group_by(.status) | map("\(.[0].status): \(length)") | join(" · ")' "$f"
