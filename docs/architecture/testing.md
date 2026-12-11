# Testing

Tests are how we know the app is safe with the user's invoices. They prove the behaviour in
`docs/product/behaviour/`, and they stop a fixed bug from coming back.

## Layers
| Layer | What | Where | Run |
|---|---|---|---|
| Rust unit | logic: money, dates, periods, numbering, placeholders, merge | `#[cfg(test)] mod tests` next to the code, or `<module>/tests.rs` | `cargo test` |
| Rust vault | read/write real files | copies of `fixtures/vaults/*` in a temp folder | `cargo test vault` |
| UI component | our `$lib/ui` components and app components | `*.test.ts` next to the component (vitest, jsdom) | `pnpm test` |
| UI screen | screens and app components against a mocked `$lib/api` (`vi.mock`) | `*.test.ts` next to the component or route | `pnpm test` |
| App flows | the running app, end to end, on a throwaway copy of `fixtures/vaults/v3-sample`: every screen a user reaches, checked on screen and in the vault files, screenshots in light and dark | `e2e/flows.py`, run by `e2e/run.py` (below) | `pnpm e2e` |
| Exploring | one-off checks while building: start, restart, native dialogs | the dev driver (`scripts/agent/drive.py`, `pnpm tauri dev` with `AGENT_DRIVE=47801`, plus `AGENT_BACKGROUND=1` so it never takes focus), scenario status `manual` (decision 0019) | by hand |
| PDF | rendered output | snapshot tests with fixture invoices (`pdf-template` skill) | `cargo test pdf` |

All but the app flows run in `scripts/agent/check.sh` (also the Stop hook), together with
`test-rules.sh`. The app flows open a window, so they run on request and before a feature passes.

## App flows (`pnpm e2e`)
- Builds a debug app with the UI built in, in the shared cache (`src-tauri/target`, so compiled
  dependencies are reused) and copies it to `src-tauri/target/e2e-app`, so it runs beside
  `pnpm tauri dev`. `--no-build` reuses the last build; `--only <name>` picks flows;
  `--keep` leaves the app open on the temp vault.
- Starts it with `AGENT_CONFIG_DIR` (debug builds only) pointing at a temp settings folder that opens
  the temp vault: the user's vaults and recent list are never seen.
- Runs in the background by default (`AGENT_BACKGROUND=1`, debug builds only): no Dock icon, the
  window behind every other window, never focused, and WebKit told to keep the page running while
  covered (it otherwise pauses animations, so menus never close). `--front` shows the window. The run
  stops if the page reports itself hidden, and warns if focus moved.
- Flows run in order on one vault, each a user doing one thing. `ui.see(...)` waits for text,
  `ui.file(path)` reads the vault, `ui.shot(step)` saves the window in light and dark.
- Writes `e2e/out/report.html`, failures first with their screenshot; exits 1 if a flow failed.
- Every feature a user can see adds its flows; a flow is never loosened to get green.

## Rules
- **Behaviour first.** A user-visible behaviour gets a scenario in `docs/product/behaviour/<area>.md`
  (Given / When / Then, the user's words) and a test tagged `// scenario: <ID>`. The check fails
  for an `auto` scenario without a test, or a tag without a scenario.
- **See it fail first.** Write the test before the code and run it: it must fail, for the reason
  you expect (not a typo or a missing import). A test you never saw fail proves nothing.
- **Bug → failing test first.** Reproduce it in a test, see it fail, then fix. Name the test after
  the behaviour, not the bug number. Never fix a data bug without a test.
- **Test the edges where invoices break:** month and year ends, leap days, weeks across two years,
  31st-of-month schedules, empty lists, one item, many items, very long text, non-ASCII names
  (č, ć, ß, é), other currencies and zero amounts, missing optional fields, hand-edited files.
- **Exact expectations.** Compare whole outputs (the full file text, the full date list), not
  `contains` or "is not empty". A test that can't fail is worse than none.
- **Names say the behaviour:** `clearing_a_known_field_removes_it`, not `test_merge_3`.
- **Deterministic.** No real clock, network, randomness or sleeps: pass dates and time in, use temp
  folders, fake SMTP. A flaky test is a bug: fix it or delete it with the reason in the commit.
- **Fictional data only.** `example.com`, `XX00` IBANs, made-up companies. `test-rules.sh` checks fixtures.
- **Fixtures are permanent.** Never edit an old fixture vault to make a test pass; add a new one.
  Migration tests read every fixture vault.

## Maintaining tests
- Don't delete, weaken or `skip`/`#[ignore]` a test to get green. If behaviour changed on purpose,
  change the scenario first, then the test, and say why in the commit.
- Skips need a reason: `#[ignore = "why"]`, `it.skip(…) // skip: why`. `.only` never gets committed.
- When a test is hard to write, the code is usually too coupled: pass in what it needs (paths,
  clock, store) instead of reaching for globals.
- Keep tests fast: the whole `check.sh` should stay under a minute after the first build.

## Checked automatically (`scripts/agent/test-rules.sh`, `clippy`)
- scenario ↔ test tags; no `.only`, no reason-less skips or `#[ignore]`
- every model struct has `extra: Extra` (decision 0013)
- no direct file writes outside `vault/file.rs` (mark a test-only line `// allow-direct-write`)
- fixtures contain no real-looking emails or IBANs
- rules files (`AGENTS.md`/`CLAUDE.md` files, `.agents/`, `.claude/`, `scripts/agent/`, behaviour docs, spec template) don't
  name the product; they say "the app"
- no `unwrap()`/`expect()` in app code (`clippy::unwrap_used`, `expect_used`; tests are allowed)

## Build cache
- `scripts/trim-cache.sh` clears `src-tauri/target` once it passes 10 GB (`CACHE_LIMIT_GB`); the
  checks and `pnpm e2e` run it first. The cache only grows, since each rebuild with other settings
  leaves its old output.
- The library is built as an `rlib` only: the `staticlib` and `cdylib` Tauri adds for iOS and
  Android were ~700 MB a build.
