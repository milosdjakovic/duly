# 0032 Ports and adapters: the core talks to the outside only through its own interfaces
Status: Accepted
Date: 2026-12-13

**Context:** the app should stay a working desktop app while the vault server (0031), a web app,
or another kind of history (a journal inside the vault, F048, instead of git) can be added later
without rewriting the core. Today the vault's files (`VaultStore`) and the keychain (`Secrets`)
are interfaces, but history is git called straight from the shell and the command (the file
writer reports to it through global state), mail goes straight to SMTP, the watcher is `notify`,
the clock is plain functions, and the core crate depends on git, mail, keychain and watcher
libraries directly, so nothing stops the next shortcut.

**Options:**
- Keep going as is; extract interfaces when the server comes. Cheap now, a big rewrite then.
- Ports and adapters (hexagonal): the core defines one trait per outside thing; adapters
  implement them in their own crate; each program (desktop, command, server) wires its own.
- Full clean architecture (use-case classes, DTOs per layer). Too much ceremony for one person.

**Decision:** ports and adapters.
- **Ports** (traits in `crates/core/src/ports/`):
  - `VaultStore`: the vault's files. Adapters: a folder (now); the server's HTTP API (later).
  - `History`: record a change, list changes, a file as it was, optional publishing (push).
    Adapters: git outside the vault (now); a journal inside the vault (F048) or the server (later).
  - `Mailer`: send one email. Adapter: SMTP from the user's account (now); the server (later).
  - `Secrets`: passwords. Adapter: the OS keychain (now); the server's store (later).
  - `Changes`: tells the core when the vault changed outside it. Adapter: file watching (now);
    the server's events (later).
  - Time: passed into the core as values (`now`, `today`) by each program; no trait needed.
  - `Settings`: this computer's app config. Adapter: `config.toml` in the app's data folder.
- **Adapters** live in `crates/adapters` (`duly-adapters`). The core crate depends on none of
  git, mail, keychain or file-watching libraries; a test fails if it does (`boundary_tests.rs`).
- **Composition:** each program builds its adapters in one place and hands them to the core:
  the desktop shell (`src-tauri`), the command (`crates/cli`), later the server. Tests use fakes.
- Not ports: PDF rendering (Typst) and TOML reading are computation, part of the core.
- The UI's port is `$lib/api` (already): Tauri now, HTTP later (platforms.md).

**Why:** each future step in 0031 and F048 becomes "write one adapter", not "touch every module";
tests get fakes instead of real SMTP, git and clocks; the rule is checked, not remembered.

**Consequences:**
- F049 moves the code in small steps; the app behaves exactly as before after each (all tests, e2e).
- A new outside dependency gets a port first. Adapters hold no business rules: what to record,
  when to send and what a change means stay in the core.
- Swapping history keeps the same Settings screen; what an adapter can't do (git can push, a
  journal syncs by itself) is a capability the port reports, so the UI shows only what applies.
