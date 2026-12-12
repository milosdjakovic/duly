# F047 The `duly` command on its own: macOS, Linux and Windows

## Goal
Anyone installs `duly` without the app, with one command per platform, and sets up which vaults
agents may use from the terminal (decision 0031). The app shows a standalone `duly` when it finds one.

## Approach
- **Binary:** `crates/cli` gets a `duly` bin behind the feature `standalone`. Without it,
  `cargo build --workspace` never writes `duly` beside the app's `Duly`, which is the same file on
  macOS's case-insensitive disk (F046 ruling).
- **Release:** a `cli` job in our own `release.yml`, so one tag makes one draft release with the app's
  installers and `duly`'s archives.
- **Install scripts:** `install.sh` and `install.ps1` are attached to every release, so
  `releases/latest/download/install.sh` always matches the binaries.
- **Rejected:** `dist` (cargo-dist). It generates and owns `release.yml` and creates the release
  itself, so it would race the app's release job on the same tag; we'd gain little for 5 targets.

## Scope
- Targets:
  - `aarch64-apple-darwin` and `x86_64-apple-darwin`;
  - `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`;
  - `x86_64-pc-windows-msvc`.

  Each is a `.tar.gz` (a `.zip` on Windows) with a `.sha256` beside it.
- `install.sh`:
  - picks the platform's archive and checks its checksum;
  - installs to `~/.local/bin` (`DULY_INSTALL_DIR` overrides; `DULY_VERSION` pins a version);
  - says if that folder isn't on the PATH.
- `install.ps1`: the same into `%LOCALAPPDATA%\Programs\duly`, added to the user's PATH.
- `duly agents`:
  - lists whether agents are on and which vaults they may use;
  - `on`, `off`, `allow PATH [--access read|drafts|files]`, `remove PATH`.
  - Granting (`on`, `allow`) needs a person: a terminal on stdin and a typed `yes`. Taking away never asks.
- Messages that said "in Duly: Settings, Agents" also name `duly agents`.
- Settings → Agents: when `duly` on the PATH is another program that isn't the app's link, it shows
  "standalone" with its path and version, and offers no install over it.

## Out of scope
- The Homebrew tap (it needs a second repository and a token; next step). apt, Scoop, winget.
- Signing and notarising the binary. `curl` downloads aren't quarantined on macOS; a browser
  download would be.
- Windows on ARM (the x64 build runs there emulated); an older glibc than Ubuntu 22.04's.

## Scenarios
AGENT-09 granting from the command needs a person, AGENT-10 installing from a release,
AGENT-11 the app shows a standalone `duly` (planned (F047)).

## Acceptance
- [ ] `cargo build --workspace` doesn't build `duly`; `-p duly-cli --features standalone` does, and its
      output on the sample vault equals the app's (`cli-capture.sh`).
- [ ] AGENT-09: `on`/`allow` without a terminal refuse and change nothing; with one and `yes` they
      change only `agents` in the config; `off`/`remove` never ask (tests seen failing first).
- [ ] AGENT-10: `install.sh` against a local fake release installs, refuses a wrong checksum, and
      honours `DULY_INSTALL_DIR` and `DULY_VERSION` (test).
- [ ] AGENT-11: `command_state` reports `standalone` with path and version (test); Settings shows it (e2e).
- [ ] The release workflow, run by hand on GitHub, builds all 5 archives.
- [ ] `scripts/agent/check.sh` passes; `pnpm e2e` passes.

## Review focus
- The confirmation can't be passed by piping `yes` into it (stdin must be a terminal).
- The config is written atomically and keeps keys the command doesn't know.
- install.sh: `set -eu`, no `sudo`, a checksum mismatch aborts before anything is moved into place.
- The release jobs upload to the tag's draft release without racing the app's job.
- Linux binaries link only to libssl3 and libdbus besides glibc (`ldd` in CI).

## Plan
- [ ] 1. `standalone` bin; same output as the app's.
- [ ] 2. `duly agents` with AGENT-09 tests; messages name it.
- [ ] 3. AGENT-11 standalone detection + Settings → Agents row + e2e.
- [ ] 4. install.sh / install.ps1 + AGENT-10 test.
- [ ] 5. Release workflow `cli` job; run it on GitHub by hand.
- [ ] 6. Docs: README install, release.md, agents behaviour, decision 0031 (no `dist`).

## Docs to update
- `README.md`, `docs/architecture/release.md`, `docs/product/behaviour/agents.md`,
  `docs/decisions/0031-*.md`, `docs/architecture/platforms.md` (step 0 done).
