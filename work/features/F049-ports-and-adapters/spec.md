# F049 Ports and adapters

## Goal
The core reaches the outside world (files, history, mail, passwords, changes, time, settings) only
through its own traits, so the vault server, a history journal (F048) or a web app later means
writing an adapter, not changing the core. The app behaves exactly as before.

## Approach
Decision 0032: traits in `crates/core/src/ports/`, adapters in a new `crates/adapters`, each
program wiring its own; moved one port per step, each step green (tests and e2e).

## Scope
- Ports: `VaultStore` and `Secrets` (exist, moved), `Mailer`, `History`, `Changes`, `Settings`;
  time is passed in as values (no `Clock` trait, notes.md).
- `History` replaces the global hooks the file writer calls today; the shell and the command
  record and push through the session, never `history::` directly.
- `crates/adapters` (`duly-adapters`): the folder vault, git history, SMTP, the keychain, file
  watching, the config file, the system clock.
- Fakes for tests in `duly-core`'s `testing` (a fixed clock, a mailer that keeps what it was given,
  history in memory).
- The boundary test also fails when `duly-core` depends on `git2`, `lettre`, `keyring` or `notify`.

## Out of scope
- A history journal (F048), the server (0031), any new behaviour or UI.

## Scenarios
None new: behaviour is unchanged; every existing scenario's test still passes.

## Acceptance
- [ ] `duly-core`'s dependency tree has no `git2`, `lettre`, `keyring`, `notify` or `tauri*` (test).
- [ ] Nothing outside `crates/adapters` calls git, SMTP, the keychain or the watcher (grep in the test).
- [ ] The shell and the command build their adapters in one function each.
- [ ] Core tests that sent mail or committed to git use the fakes, except the adapters' own tests.
- [ ] `scripts/agent/check.sh` passes; `pnpm e2e` passes; `duly` output unchanged on the sample vault.

## Review focus
- History still records every save and every change made outside the app, with the same messages.
- Push after each change still pushes, once, after the commit.
- No port leaks an adapter type (a `git2::Oid`, a `lettre::Message`) into the core.
- Startup and the watcher's timing unchanged (cloud folders that appear late).

## Plan
- [x] 1. `ports` module: `VaultStore` and `Secrets` moved there (old paths re-exported). (check.sh → passes)
- [x] 2. `Clock`: no trait, time is passed in as values (Ruling in notes.md); the config backup
      stamp moves with the Settings port (6).
- [x] 3. `Mailer` port; `SmtpMailer` adapter; the shell wires it in `wiring.rs` (check.sh → passes).
- [x] 4. `History` port; `GitHistory` adapter; the core words changes and pushes after a change
      (`after_change`); shell and command wire it (check.sh, e2e history and agents → pass).
- [x] 5. `Changes` port; `FolderWatcher` adapter; the shell wires it (check.sh, e2e sync conflict, history → pass).
- [x] 6. `Settings` port; `ConfigStore` is its adapter and stamps a broken file itself (check.sh → passes).
- [x] 7. `crates/adapters` (watcher, keychain, git, SMTP); the core drops notify, keyring, git2, lettre,
      uuid; core mail tests use `testing::Mailbox`, wire tests moved to the adapter; boundary test.
      (cargo test --workspace, e2e 38/38 with the date pinned)
- [x] 8. Docs: architecture/ports-and-adapters.md, overview, storage, platforms, email, Rust rules.

## Docs to update
- `docs/architecture/ports-and-adapters.md` (new), `overview.md`, `storage.md`, `platforms.md`,
  `src-tauri/AGENTS.md` (where adapters go), `docs/INDEX.md`.
