# F047 notes

- 2026-12-12 The app held the config in memory, so its next save undid `duly agents` changes made
  while it ran. Now every save keeps the agents' section as on disk; Settings reloads it.
- 2026-12-12 The confirmation needs stdin to be a terminal: a pipe (`yes | duly agents on`) is
  refused (checked). An agent driving a pseudo-terminal on purpose could still answer; it's a
  guard against granting in passing, not a security boundary (said in AGENT-09).
- 2026-12-12 macOS `script` mangles piped answers (sends ^D first); drive a pty from Python
  (`pty.fork`) to try the prompt by hand. Don't name a script `tty.py`: it shadows the module.
- 2026-12-12: Linux `duly` links only glibc and zlib (no libssl, no libdbus): the release job's
  readelf check allows those plus OpenSSL 3 and D-Bus. glibc 2.35+ (built on Ubuntu 22.04).
- 2026-12-12: specta splits a struct with an `Option` field into `_Serialize`/`_Deserialize`
  types; `CommandState.version` is a `String`, empty when unknown, to keep one type.
- 2026-12-12: the e2e flows share state: `agent import` needs the vault at "edit files", which the
  `agents` flow leaves; `--only agent` alone fails later in it (needs flows between them).
- 2026-12-12: review: whatever is named `duly` on the PATH runs for `--version`, so it's killed
  after 2 s; vault paths compare as real folders (`same_folder`); `duly.cmd` on Windows is never
  standalone; install scripts run the new binary before swapping it in.
- 2026-12-12: release run 48994507098 (workflow_dispatch): all five `cli` jobs passed, each native
  one installed through its script (install.ps1 on Windows) and ran.
