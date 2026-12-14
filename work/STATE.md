# State
Updated: 2026-12-14

## Now
Nothing in progress. F018 Reports done; 0.2.0 drafted, not published (user's call).
F019 parked; F048 history journal is an idea (needs a decision first).

## Done 2026-12-14
- F018 Reports (income, unpaid by age, tax, CSV); F049 ports and adapters (`crates/adapters`).

## Done earlier
- F047 standalone duly, F046 core and cli crates, decision 0031 (server later), palette morph.
- F020 installers (unsigned, 0027), F034 history, F033 duly + MCP, F017, F016, F029, F013, F035.

## Tell the user at the end
- Their email account (Settings, Email) isn't added yet: sending needs it.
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
