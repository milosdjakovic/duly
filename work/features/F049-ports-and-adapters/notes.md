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
- 2026-12-14: Ruling: the folder vault (`FileVault`) and `ConfigStore` stay in the core — std
  only, no outside library, and the core opens vaults by path; they move beside the server's
  adapters when there's a second one — cost if wrong: a mechanical move later.
- 2026-12-14: Ruling: the core checks addresses itself (`email::outgoing`), so mail validation
  doesn't need the mail library; the SMTP adapter's tests check both agree on a table of cases.
- 2026-12-14: e2e flows depended on the real date (schedule weeks shift each Monday, then every
  invoice number after): debug builds take `AGENT_TODAY`, `e2e/run.py` pins 2026-12-12.
- 2026-12-14: Ruling: the palette's "shrinks with the results" e2e check accepts the first
  narrower frame from opacity 0.1 (seen at 0.24 under load); waiting for the results means none
  before 0, and the flow still fails on that behaviour — cost if wrong: none.
- 2026-12-14: Left in the core: `cloud.rs` uses macOS's file manager (objc2) to bring back iCloud files the system evicted; it serves the folder vault and could become part of its adapter later.
- 2026-12-14: Review: the core's address rules accepted names the mail library refuses
  (`Jane (Work) <a@b.c>`), which would number an invoice and then not send it. Fixed: display
  names are parsed word by word, combining marks and `_` in domains allowed, `""@x` refused; the
  cross-check now requires "core accepts ⇒ library accepts" on odd inputs, equality on usual ones.
  `after_change` got a core test with a recording `History`.
- 2026-12-14: Ruling (review nit): "Pushed HH:MM" uses the time the change was recorded, not
  after the push; at most a minute apart — cost if wrong: none.
- 2026-12-14: Left for the server: `history::by_app` reads the vault folder with `std::fs` to
  tell the app's writes from outside ones; a vault server's adapter would need it through the
  port (or `VaultStore`). Not a regression; folder vaults only today.
