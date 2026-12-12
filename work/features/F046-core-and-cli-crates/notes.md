# F046 notes

- 2026-12-12 Ruling: no `duly` bin in `crates/cli` yet — on macOS's case-insensitive disk `duly` and the
  app's `Duly` are one file in `target/debug`, so each build overwrote the other (a bare `duly` started
  the app) — cost if wrong: none, the standalone binary's name is settled with its release (next feature).
- 2026-12-12 A hand-edited `Cargo.lock` doesn't test the boundary check: cargo rewrites it before the
  test runs. Break it with a real dependency in a crate's `Cargo.toml` instead.
- 2026-12-12 Review (fresh agent): no blockers; fixed the ellipsis scan and rules-file checks for `crates/`,
  the boundary test (now `Cargo.lock`, catches renamed and indirect deps), `cloud`, `periods`,
  `threshold` private again.
