# Ports and adapters

How the core talks to the outside world (decision 0032, F049). The core defines one trait, a
**port**, per outside thing; an **adapter** implements it with a real library; each program
picks its adapters in one place. So a vault server, a history journal (F048) or a web app later
is "write one adapter", not "change the core".

## The ports (`crates/core/src/ports/`)

| Port | What the core asks | Adapter today | Later |
|---|---|---|---|
| `VaultStore` | read, write, list, trash the vault's files | `FileVault`, a folder (core) | the vault server's HTTP API |
| `History` | record a change, list changes, a file as it was, publish | `GitHistory`, git outside the vault (`crates/adapters/src/git.rs`) | a journal inside the vault (F048); the server |
| `Mailer` | send one email from one of the user's accounts | `SmtpMailer` (`crates/adapters/src/smtp.rs`) | the server |
| `Secrets` | passwords by key | the OS keychain (`crates/adapters/src/keychain.rs`) | the server's store |
| `Changes` | tell me when the vault changed outside me | `FolderWatcher` (`crates/adapters/src/watch.rs`) | the server's events |
| `Settings` | this computer's app settings | `ConfigStore`, `config.toml` (core) | the server's own |

- **Time** is passed into the core as values (`now`, `today`) by each program; no trait.
  Debug builds take `AGENT_TODAY` (the e2e run pins its day).
- **Not ports:** PDF rendering (Typst) and reading TOML are computation, part of the core.
- **The UI's port** is `$lib/api`: Tauri today, HTTP later (platforms.md).

## Who decides what
- The core decides **what and when**: what a change is called ("Invoice AS-37/2026 changed",
  "Changed outside the app"), when history records and pushes (`history::after_change`), what an
  email says, who it goes to, and whether an address is valid (`email::outgoing`).
- An adapter only **does**: stores a snapshot, sends bytes, reads a password. It holds no business
  rule, so swapping it changes nothing the user sees except what it can do (`History::can_publish`).

## Wiring
- `src-tauri/src/wiring.rs`: the desktop app's adapters (keychain, SMTP, git, folder watching,
  `config.toml`).
- `crates/cli/src/wiring.rs`: the `duly` command's (git history for agents' steps).
- A server would have its own. Nothing else names an adapter type.

## Checked
- `crates/core/src/boundary_tests.rs`: `duly-core` depends on no `git2`, `lettre`, `keyring`,
  `notify` or `tauri*`, and no core file names one.
- Core tests use fakes (`testing::Mailbox`, a mailer that keeps what it's given); each adapter's
  own tests run it for real (a local SMTP server, real git, real file events). The SMTP adapter's
  tests also check the core's address rules agree with the mail library.

## Adding one
1. A new outside thing: a trait in `ports/`, in the core's words (no library types in it).
2. The adapter in `crates/adapters`, with tests against the real thing.
3. A fake in `testing.rs` if core tests need one.
4. Wire it in each program's `wiring.rs`; add its library to `ADAPTERS_ONLY` in the boundary test.
