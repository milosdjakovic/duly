# F008 notes

- 2026-12-08 Review (fcd5c9d^..ebe1f96): blocker `pad:70000` panicked in `format!` → widths over 32 are a
  bad filter. Should-fix, all with tests: `\{{` no escape in file paths (Windows `\`), a gap in a file path
  prints `-`, `{{period.month}}` warns for languages without names (`Value::Month`), an unclosed `{{`
  before another placeholder keeps both, `sr-Latn` amounts, `default` keeps the Unknown warning.
- Ruling: `{{period.year}}` stays the calendar year of the period's start, documented next to
  `{{period.week}}` (ISO) — a weekly pattern that needs the ISO year can use `{{period.start | date:"YYYY"}}`
  only approximately; add `{{period.iso_year}}` if a user asks — cost if wrong: a week-1 file named under the old year.
- Open nits: `\"` outside quotes inside braces counts as text (`{{x \" }}` reads unclosed); two custom fields
  whose labels give the same key: the later one wins silently (keys are kept once written, so only hand edits hit it).
