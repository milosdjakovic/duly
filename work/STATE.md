# State
Updated: 2026-12-12

## Now
F046 passes: Cargo workspace with crates/core (no Tauri) and crates/cli (duly + MCP); the app
behaves as before (434 Rust tests, same duly output, e2e 37/37). Decision 0031 records the vault
server, web, mobile and standalone duly plans. Next: the standalone duly release (its binary
can't be named `duly` beside `Duly` in one build folder on macOS), when the user wants it.

## Done 2026-12-09
- Final pass: e2e 30/30 with screenshots seen; History push time reads "Pushed 2026-12-09 23:25".
- F020 installers from CI (release.yml; unsigned, decision 0027), F034 vault history,
  F033 duly command + MCP, F017 exports/backup/conflicts, F016 reminders.
- F029 appearance, F013 (quantity asked when billing), F032 (reviewed; exchange rates later).
- F035 CSV import (their 37 invoices are in their vault), F014, F036, F012.

## Tell the user at the end
- Their email account (Settings, Email) isn't added yet: sending needs it.
- Their vault moves to format v4 on first save.
- Flaked once, not reproduced in 10 more runs (6 Rust, 4 UI under load): UI "marks a sent invoice paid";
  Rust watch:: timing tests.
## Blockers
Disk tight: scripts/trim-cache.sh clears target past 10 GB. iCloud evicts vault files
("Resource deadlock avoided"): `brctl download <file>`.

## Settled
- Tax: codes; line → invoice → service → client → company (home/abroad) → rules (0020, 0026).
  The app says "VAT" (user: localise later). Releases unsigned from CI (0027).

## Open questions (for the user's accountant)
- Wording of the two Serbian preset tax codes; company tax and threshold not set yet.
