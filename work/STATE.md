# State
Updated: 2026-12-21

Standing notes only. What is in progress and next: `tools/flow/bin/flow status` and the GitHub
issues (decision 2026-12-16-1423-adopt-the-project-flow).

## Blockers
Disk tight: scripts/trim-cache.sh clears target past 10 GB. iCloud evicts vault files
("Resource deadlock avoided"): `brctl download <file>`.

## Settled
- Never send invoices automatically from the user's machine (AGENTS.md) until they decide otherwise.
- Tax: codes; line → invoice → service → client → company (home/abroad) → rules (0020, 0026).
  Releases unsigned from CI (0027).
- The accountant's questions (#1 VAT wording, #2 reports) are settled and closed.
