# F049 notes

- 2026-12-13: Ruling: no `Clock` trait — the core already takes time as values (`now`, `today`)
  from its caller, which is the port; the system clock is read only by adapters (the folder
  vault's trash, the config file's backup name) and by each program's wiring — cost if wrong: a
  trait later, mechanical.
- 2026-12-13: Ruling: the "what the app wrote" list (`history::wrote`/`removed`, called by the
  folder vault) stays in the core as a global — it's the core's knowledge, fed by an adapter; the
  port gets changed files and the core words them — cost if wrong: a per-vault tracker object later.
- 2026-12-13: `agent import` fails when run alone (`--only agent`): it needs flows that run before
  it in the full suite. Not a regression; the full suite passes.
