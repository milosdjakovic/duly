# Tasks, Paper size setting

- [x] Fill in the proposal
- [x] Vault: `paper` on the identity, `format_version` 5, v4 read as A4, a v5 fixture vault
- [x] Snapshot the paper size on a sent invoice, so its PDF never changes
- [x] Template data: `paper`, pinned in `data-v1.json`; the default template reads it
- [x] Check the default template's layout on US Letter, one page and two
- [ ] Company settings: a Paper size choice, A4 or US Letter
- [x] Tests: core round-trip and migration, PDF page size, sent invoice unchanged
- [ ] E2E: choose US Letter, see the Letter preview; check the screenshots
- [ ] Update each living spec the proposal names
- [ ] Add the changelog line, changelog.d/14-paper-size-setting.md

## Stopped at

Last done: core, format v5, snapshot, template data and tests; Letter pages looked at
Next: the company form's Paper size choice, then e2e
Open questions: none
