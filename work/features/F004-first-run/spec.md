# F004 App config + first run

## Goal
On first start I create or open a vault; later starts reopen it. Damaged or foreign folders are
explained, never silently changed. Each vault carries a guide that tells AI agents its rules.

## Approach
Logic in Rust (config, folder inspection, guide, problem scan), screens thin. Tests: Rust for logic,
vitest with a mocked `$lib/api` for screens, plus WebdriverIO + the embedded WebDriver plugin (debug
builds only) for the three end-to-end smoke flows, timeboxed to one plan step; if it doesn't run on
macOS, the verifier role covers them and a decision record says so.
Not: Playwright on the dev server (fake backend, browser download); official tauri-driver (no macOS).

## Scope
- App config `config.toml` in the OS config folder: current vault, recent vaults (≤ 10, name, path,
  last opened), `extra` kept. Written atomically via `vault/file.rs`.
- Folder inspection: vault · empty · not a vault · damaged (counts, error + line) · too new · missing
  (with a short retry for cloud placeholders).
- Commands: startup state, inspect, create, make vault, repair, open, forget recent, restore guide,
  reveal in file manager. Folder picker: tauri-plugin-dialog behind `$lib/api`.
- Agent guide: `AGENTS.md` (app section between `<!-- app:start -->`/`<!-- app:end -->` markers,
  user text kept) + one-line `CLAUDE.md`; written on create/make/repair/restore, updated when the
  app section is out of date, never recreated once deleted.
- Problem scan on open: every `*.toml` must parse; list path, error, line. Never rewrites them.
- Screens: welcome (create, open, recents with missing marks and notices), a minimal home stub with
  the problem list, Settings → Vault. Light and dark.

## Out of scope
- Live problem panel and conflict copies (F030). Identity setup (F005). Window state, email refs.
- Several vaults open at once.

## Scenarios
SETUP-01 … SETUP-13 in `docs/product/behaviour/setup.md`.

## Acceptance
- [x] Each SETUP scenario is `auto` (Rust or vitest): 13/13, check.sh 2026-12-07.
- [x] Fresh start shows welcome; a created vault has `vault.toml` + guide; restart reopens it (user, running app)
      (running app; restart + missing vault verified via files, screens not yet seen — notes.md).
- [x] No file outside the chosen folder and the config file is written (actions tests list the whole temp dir).
- [x] Welcome and Settings → Vault checked in light and dark (user, 2026-12-07).
- [x] `scripts/agent/check.sh` passes (96 Rust, 21 UI tests, 2026-12-07).

## Review focus
- A path that writes into a folder before the user confirmed (create, make, repair).
- Missing vs unreadable vs offline confused, leading to "make a vault" on a real vault.
- Config corruption: an unreadable `config.toml` must not crash startup or lose recents silently.
- Guide markers: user text outside them lost, or duplicated sections.
- Paths with spaces, non-ASCII (`Računi`), symlinks, iCloud folders.

## Plan
- [x] 1. `config.rs`: AppConfig load/save/remember/forget (config dir passed in) + tests.
- [x] 2. `setup/inspect.rs` (Ruling in notes): folder states incl. damaged counts, too new, missing retry + tests.
- [x] 3. `setup/guide.rs`: write/update/restore with markers + tests (SETUP-11).
- [x] 4. Create / make / repair / problem scan + tests (SETUP-02/03/04/07/08/09/10).
- [x] 5. Commands + app state + dialog plugin + bindings; startup state (SETUP-05/06/12).
- [x] 6. Welcome screen + components, vitest (SETUP-01/03/04/06/12).
- [x] 7. Home stub with problems, Settings → Vault, vitest (SETUP-10/13).
- [x] 8. End-to-end harness spike for the three verify flows (or verifier + decision record).
- [x] 9. Verify, docs, review, wrap.
<!-- Commits 23fcc3b..HEAD; each step ended with cargo test / pnpm test green. -->

## Docs to update
- `docs/architecture/storage.md` (app config file, inspection), `docs/architecture/testing.md`
  (harness), `docs/vault-format/README.md` (AGENTS.md/CLAUDE.md in the layout), glossary (damaged
  vault, agent guide), decision record for the harness.
