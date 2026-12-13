# F049 notes

- 2026-12-13: Ruling: no `Clock` trait — the core already takes time as values (`now`, `today`)
  from its caller, which is the port; the system clock is read only by adapters (the folder
  vault's trash, the config file's backup name) and by each program's wiring — cost if wrong: a
  trait later, mechanical.
