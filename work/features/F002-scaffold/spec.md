# F002 Scaffold the app

## Goal
A running Tauri 2 app with the agreed structure, so every later feature only adds code.

## Scope
- Tauri 2 + Svelte 5 + TypeScript (SvelteKit in SPA/static mode) + Tailwind, pnpm. App name "Duly",
  identifier e.g. `app.duly.desktop`.
  Scaffold into a temp folder and move the files in, because the repo isn't empty.
- `src/lib/styles/tokens.css` with neutral tokens; Tailwind reads them.
- shadcn-svelte initialised with its output in `src/lib/ui/vendor/`; first wrapped components:
  Button, Input, Select, Dialog (via the `add-ui-component` skill), exported from `src/lib/ui/index.ts`.
- ESLint `no-restricted-imports`: `bits-ui` and `$lib/ui/vendor/*` are forbidden outside `src/lib/ui/`.
- Rust: module folders from `docs/architecture/overview.md` as empty modules; one `ping` command.
  Generated TS bindings (`tauri-specta`) for that command.
- `src/CLAUDE.md` and `src-tauri/CLAUDE.md` with the area rules (≤ 40 lines each).
- `init.sh` installs deps and builds; `scripts/agent/check.sh` runs rustfmt check, clippy, cargo test,
  svelte-check, eslint, vitest.
- One placeholder screen that calls `ping` and shows the result with our Button.

## Out of scope
Vault logic, any real screens, installers.

## Acceptance
- [x] `pnpm tauri dev` opens a "Duly" window (verified: process + window titled Duly).
- [x] The button calls Rust and shows the reply (confirmed by the user, 2026-12-06).
- [x] `./init.sh` succeeds on a clean clone (with Rust and Node installed).
- [x] `scripts/agent/check.sh` passes.
- [x] Adding `import 'bits-ui'` to a file in `src/routes/` makes lint fail.
- [x] `docs/architecture/overview.md` and `ui-layer.md` updated to match what exists.
