# State
Updated: 2026-12-16

## Now
Nothing in progress. F032 closed (VAT watch optional, TAX-19). The ? help moved to the top bar.
0.2.0: the user said publish it once these are done. F019 parked; F048 needs a decision.

## Done 2026-12-16
- PDF-18 square pages; NAV-04 help in the bar; TAX-19 and F032 closed.

## Done earlier
- F018 Reports, F049 adapters, F047 standalone, F046 crates, decision 0031, palette morph.
- F020 installers (unsigned, 0027), F034 history, F033 duly + MCP, F017, F016, F029, F013, F035.

## Tell the user at the end
- Their email account (Settings, Email) isn't added yet: they'll add it later.
- Their vault moves to format v4 on first save.

## Blockers
Disk tight: scripts/trim-cache.sh clears target past 10 GB. iCloud evicts vault files
("Resource deadlock avoided"): `brctl download <file>`.

## Settled
- Never send invoices automatically from the user's machine (AGENTS.md) until they decide otherwise.
- Tax: codes; line → invoice → service → client → company (home/abroad) → rules (0020, 0026).
  Releases unsigned from CI (0027).

## Open questions (for the user's accountant)
- Wording of the two Serbian preset tax codes; company tax and threshold not set yet.
- Reports: tax by supply or issue date; the 30-day groups; CSV columns (F018 spec).
