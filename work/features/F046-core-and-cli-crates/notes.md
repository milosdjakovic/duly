# F046 notes

- 2026-12-12 Ruling: no `duly` bin in `crates/cli` yet — on macOS's case-insensitive disk `duly` and the
  app's `Duly` are one file in `target/debug`, so each build overwrote the other (a bare `duly` started
  the app) — cost if wrong: none, the standalone binary's name is settled with its release (next feature).
