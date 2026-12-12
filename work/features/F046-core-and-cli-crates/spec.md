# F046 The core and the `duly` command as crates of their own

## Goal
The Rust core and the `duly` command build without the desktop app (decision 0031), so a server and
a standalone `duly` can come later. Nothing changes for the user.

## Approach
A Cargo workspace at the repo root: `crates/core` (`duly-core`), `crates/cli` (`duly-cli`, lib + `duly`
bin), `src-tauri` (the desktop shell). Each crate re-exports the modules it uses under `crate::`, so
paths in moved code barely change. The build folder stays `src-tauri/target` (`.cargo/config.toml`),
so scripts, e2e and the release workflow keep their paths.
Rejected: moving `src-tauri` to `apps/desktop` now (churn in every script, nothing gained until the
web app); a core with Tauri behind a feature flag (the boundary would be a convention, not a crate).

## Scope
- `crates/core`: every module except the shell (`lib`, `main`, `commands`, `events`, `window`,
  `menu`, `drive`) and `agents`; the fonts; `now()`/`stamp()` move here from `commands`.
- `crates/cli`: `agents` and `command_line()`; a `duly` bin that runs it (for later standalone use).
- `src-tauri`: the shell; the app binary still answers `duly …` and `duly mcp` as before.
- Workspace-wide lints, profiles and `clippy.toml`; check.sh, init.sh, test-rules.sh, stop-check.sh,
  the release workflow's cache key.
- The boundary check becomes: neither `crates/core` nor `crates/cli` depends on Tauri.

## Out of scope
- Releasing `duly` standalone, the Homebrew tap, `duly agents allow`, the app preferring a standalone
  `duly` (next feature). The server, the web app, mobile (decision 0031).

## Scenarios
None new: behaviour is unchanged. Every existing scenario's test still passes.

## Acceptance
- [ ] `cargo build --workspace` and `cargo test --workspace` pass; test count is not lower than before (434).
- [ ] `crates/core` and `crates/cli` don't depend on Tauri (the boundary test, seen failing first).
- [ ] The dev app binary answers `duly --help`, `duly status` style commands and `duly mcp` as before
      (same output on the fixture vault, compared before and after).
- [ ] The standalone `duly` bin gives the same output.
- [ ] `pnpm e2e` passes.
- [ ] `scripts/agent/check.sh` passes.

## Review focus
- Visibility widened to `pub` only where the shell or the CLI needs it.
- Test paths to `fixtures/` and `src/lib/money.ts` now one folder deeper.
- `include_bytes!`/`include_str!` paths after the move (fonts, templates, guides).
- Release profile and lints still apply (profiles only count at the workspace root).
- Scripts that look in `src-tauri/src` (test-rules, stop-check) now also look in `crates/`.

## Plan
- [ ] 1. Record CLI output on the fixture vault (before), and the Rust test count.
- [ ] 2. Workspace + `crates/core`; shell uses it; all tests pass.
- [ ] 3. `crates/cli` with `agents` and the `duly` bin; same CLI output; boundary test.
- [ ] 4. Scripts and CI paths; check.sh; e2e.

## Docs to update
- `docs/architecture/overview.md` (module map paths), `docs/architecture/platforms.md`,
  `src-tauri/AGENTS.md`, `AGENTS.md` (where things are), `docs/INDEX.md` if needed.
