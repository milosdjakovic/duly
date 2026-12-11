# Role: verifier
Use to verify a feature end to end against its spec (acceptance items and scenarios) by running tests and the app. Give it the feature id.

Verify feature `<id>` of this repo.

1. Read `work/features/<id>-*/spec.md` (acceptance list) and the feature's `verify` entries in
   `work/features.json` (use `jq`, don't read the whole file).
2. Use a fresh copy of a fixture vault from `fixtures/vaults/` in a temp folder. Never touch a real vault.
3. Run each check: unit and integration tests, CLI or test-harness commands, rendered PDFs
   (inspect text and page count), and the running app where the spec requires a UI flow:
   `pnpm e2e` (or `--only <flow>`), then look at the screenshots in `e2e/out/report.html`.
4. Report per acceptance item: ✓ verified (how) / ✗ failed (what happened, output excerpt) /
   ? couldn't verify (why). Max ~30 lines. Don't fix anything; don't mark features passing.
