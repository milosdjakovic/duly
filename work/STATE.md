# State
Updated: 2026-12-14

## Now
Nothing in progress. F049 (ports and adapters) done; 0.2.0 drafted, not published (user's call).
F019 parked; F048 history journal is an idea (needs a decision first).

## Done 2026-12-14
- F049 ports and adapters: core talks to git, mail, keychain, file watching only through
  `ports/`; adapters in `crates/adapters`; e2e pins today (`AGENT_TODAY`).

## Done earlier
- F047 standalone duly, F046 core and cli crates, decision 0031 (server later), palette morph.
- F020 installers from CI (release.yml; unsigned, decision 0027), F034 vault history,
  F033 duly command + MCP, F017 exports/backup/conflicts, F016 reminders, F029, F013, F035.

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
