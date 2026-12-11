# F020 Installers

## Goal
Installers for macOS, Windows and Linux made by CI, so the app installs like any other app
(decision 0027).

## Approach
1. `.github/workflows/release.yml`: by hand or on a `v*` tag; one job per system with
   tauri-action; installers attached to the run, and on a tag to a draft release.
2. macOS: one universal app (Apple silicon and Intel) in a `.dmg`. Windows: `.msi` and a setup
   `.exe`. Linux: `.deb`, `.rpm`, `.AppImage`.
3. Unsigned for now; docs/architecture/release.md says how to install them and how to sign later.
4. Release builds compile and pass clippy without debug-only code (the dev driver, the test
   secrets file, the bindings export).

## Acceptance
- [x] 1. CI built `.msi`, setup `.exe`, `.deb`, `.rpm`, `.AppImage` (run 48392395555).
- [x] 2. The universal macOS app, built on this Mac: both architectures, starts, `duly --version`,
  `duly help`, and `duly mcp` answers initialize and tools/list.
- [x] 3. CI built the universal `.dmg` (rerun after GitHub's macOS runners were at capacity): both
  architectures, `duly --version` answers.

## Limits
- First open: macOS right-click → Open; Windows SmartScreen → Run anyway.
- No auto-update yet; install the next version over the old one.
