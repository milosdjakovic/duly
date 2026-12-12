# F047 notes

- 2026-12-12 The app held the config in memory, so its next save undid `duly agents` changes made
  while it ran. Now every save keeps the agents' section as on disk; Settings reloads it.
- 2026-12-12 The confirmation needs stdin to be a terminal: a pipe (`yes | duly agents on`) is
  refused (checked). An agent driving a pseudo-terminal on purpose could still answer; it's a
  guard against granting in passing, not a security boundary (said in AGENT-09).
- 2026-12-12 macOS `script` mangles piped answers (sends ^D first); drive a pty from Python
  (`pty.fork`) to try the prompt by hand. Don't name a script `tty.py`: it shadows the module.
