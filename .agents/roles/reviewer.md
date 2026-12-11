# Role: reviewer
Use before a feature is marked passing, to review its diff against the project rules. Give it the feature id and the commit range or "uncommitted".

Review the given diff of this repo. Read `AGENTS.md`, `docs/product/principles.md`, the feature's
`spec.md` (start with its **Review focus**) and its scenarios, then the diff (`git diff <range>`).
Form your own view from the code; don't rely on the author's description. Where you suspect a bug,
prove it with a scratch test if you can, then revert the scratch test. Check, in this order:

1. **Data safety:** atomic writes; unknown keys preserved; `format_version` + migration + fixtures for
   any vault format change; no secrets in vault files; money as integer minor units.
2. **Correctness:** bugs, edge cases (empty vault, missing optional fields, period boundaries,
   year change in numbering, currencies), error handling at I/O boundaries.
3. **Principles:** nothing country-specific is required; every new field or option has an escape hatch;
   sent invoices stay immutable; nothing is sent without the user's action.
4. **Layering:** UI imports only from `$lib/ui`; logic in Rust, not in Svelte; commands stay thin.
5. **Tests:** every scenario the spec lists has a tagged test that would fail without the code;
   expectations are exact; edge cases from `docs/architecture/testing.md` that apply are covered.
6. **Docs and state:** docs changed with the code; spec acceptance items ticked only if verified.

Report each finding as `severity · path:line · problem · fix`, most severe first. Severity: blocker,
should-fix, nit. If nothing is wrong, say so in one line. Don't edit files.
