# State
Updated: 2026-12-12

## Now
Nothing in progress. F047 done (duly on its own: 5 platforms, install scripts, duly agents,
Settings shows it); the Homebrew tap is its next step when asked. Nothing tagged or published.

## Done 2026-12-12
- F047 standalone duly, F046 core and cli crates, decision 0031 (server later), palette morph.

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
