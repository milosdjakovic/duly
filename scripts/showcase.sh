#!/usr/bin/env bash
# The UI showcase (src/routes/showcase) in the browser. The app's dev server (`pnpm tauri dev`)
# already serves it on port 1420: use it when it runs, else start a dev server of its own.
set -euo pipefail
cd "$(dirname "$0")/.."
if curl -s -o /dev/null --max-time 2 http://localhost:1420/; then
	open http://localhost:1420/showcase
	echo "Showcase: http://localhost:1420/showcase (the app's dev server)"
else
	exec pnpm exec vite dev --open /showcase
fi
