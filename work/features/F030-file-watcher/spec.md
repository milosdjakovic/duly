# F030 File watcher

## Goal
Screens follow outside changes to the vault (hand edits, agents, sync) within about a second,
without ever overwriting unsaved edits; quitting with unsaved edits asks first.

## Approach
Rust watches the open vault (`notify` with a 300 ms debouncer; polling every 2 s if native watching
fails) and checks every 2 s that the folder is reachable. It sends typed events (tauri-specta):
`VaultChanged { paths }` (vault-relative, hidden folders and temp files dropped) and
`VaultReachable { reachable }`. Screens reload what they show and compare revisions, so the app's
own saves are no-ops. Quit and window close are held in Rust while the UI reports unsaved edits,
and the UI asks.
Not: the UI watching files itself (no fs access from the UI); a list of the app's own writes to
suppress (revisions already make echoes harmless).

## Scope
- `src-tauri/src/watch.rs`: path filter, debounced watcher with polling fallback, reachability
  checks; started for the open vault and replaced on switch.
- Events `VaultChanged`, `VaultReachable`, `QuitRequested`; commands `vault_problems`,
  `set_unsaved`, `quit`. Exit and close held while unsaved.
- UI: Companies list and form react (silent reload with a note, unsaved-edits bar, deleted bar);
  leave prompt with Save / Don't save / Cancel, also on quit; vault-unreachable bar; live problem list.

## Out of scope
- Conflict copies and their resolution (F017). Several windows. Watching outside the vault.

## Scenarios
VAULT-10 … VAULT-18 in `docs/product/behaviour/vault.md` (VAULT-15 manual).

## Acceptance
- [x] VAULT-10…14, 16…18 `auto`; VAULT-15 checked 2026-12-07 in the running app (dev driver): close button, menu ⌘Q, Dock quit; Cancel / Save / Don't save.
- [x] Editing a company file in a text editor updates the open screen within ~1 s (running app, companies and clients).
- [x] With unsaved edits, an outside change shows the bar and nothing is overwritten (running app).
- [x] The app's own saves don't trigger a refresh loop (VAULT-17 + running app: no note, no bar after ⌘S).
- [x] `scripts/agent/check.sh` passes.

## Review focus
- A reload that drops unsaved edits; a quit that loses them; a quit that can never happen (stuck flag).
- Watcher threads leaking across vault switches; events from the previous vault after a switch.
- Bursts (hundreds of files), renames (atomic write = temp + rename), case-only renames on macOS.
- Paths outside the vault (symlinks), non-UTF-8 names, `.duly/` and `*.tmp` noise.

## Plan
- [x] 1. `watch.rs`: path filter + batching + reachability, tests (real temp folder).
- [x] 2. Events, start/replace watcher on open/switch, `vault_problems`, bindings.
- [x] 3. Quit and close held while unsaved: `set_unsaved`, `quit`, `QuitRequested`.
- [x] 4. `$lib/api` event helpers; page: unreachable bar, live problems (VAULT-16, 18).
- [x] 5. Companies list and form react; leave and quit prompts (VAULT-10…14, 17).
- [ ] 6. Verify in the running app, docs, review, wrap.
