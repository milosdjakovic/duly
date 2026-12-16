# State
Updated: 2026-12-16

Standing notes only. What is in progress and next: `tools/flow/bin/flow status` and the GitHub
issues (decision 2026-12-16-1423-adopt-the-project-flow).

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
- Questions for the user's accountant: issues #1 and #2.
