# F007 notes

- 2026-12-07: specta refuses `i64`; money fields carry `#[specta(type = Option<f64>)]` (still integer minor units on the wire).
- 2026-12-07: all services share one file, so a save checks the whole file's revision; "Save mine into it" saves this service into the current version and leaves the others as they are.
- 2026-12-07: the Select wrapper showed an item whose value is "" ("Automatic") dimmed, as a placeholder; it now dims only a value no item has.
- 2026-12-07: a test page that renders Settings needs the tax commands mocked (Settings includes the tax codes).
- 2026-12-07: review fixes. Tax codes are deleted in Rust (uses checked and written in one step). A tax code changed outside the app asks before it's overwritten. Line defaults keep a rate with its own currency. A rate needs a currency. Currency decimals come from one ISO 4217 table in Rust, mirrored in money.ts and checked by a Rust test (the browser's Intl data says 0 for HUF and IDR). Lists of records pair edited entries by slug, id or client + service, so comments stay with their entry.
