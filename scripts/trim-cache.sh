#!/usr/bin/env bash
# Clears the Rust build cache (src-tauri/target) once it passes a limit, CACHE_LIMIT_GB or 10 GB.
# The cache only grows: every rebuild with other settings leaves its old output behind. The next
# build after a clear takes a few minutes.
set -euo pipefail
dir="$(cd "$(dirname "$0")/.." && pwd)/src-tauri/target"
limit_gb="${CACHE_LIMIT_GB:-10}"
[ -d "$dir" ] || exit 0
kb=$(du -sk "$dir" | cut -f1)
if [ "$kb" -gt $((limit_gb * 1024 * 1024)) ]; then
	echo "The build cache is $((kb / 1024 / 1024)) GB, over ${limit_gb} GB: clearing it."
	command rm -rf "$dir"
fi
