# F010 notes

- 2026-12-08: built on the user's "proceed how you see better and fit"; decision 0024 taken on my
  recommendation (PDF saved on send to the output path, Export for copies, preview as images).
- Ruling: a failed PDF write at Send leaves the invoice numbered and not sent (Send tries again),
  instead of rendering before numbering — the PDF needs the number and the snapshot; cost if
  wrong: one extra state the user already knows (Not sent). PDF-05 says so.
- Ruling: a draft can be exported (decision 0023 says any invoice) with "DRAFT" across the page
  and named `draft-<client>.pdf`, so its coming number is never taken for final.
- Pitfall: the sample vault's AS-37/2026 has no `[numbering]` and a names-only snapshot, so its
  PDF shows names only (correct: a sent invoice prints what it was sent with). Tests add the
  numbering to get AS-38/2026 for drafts.
- Pitfall: Typst reads a line starting with `+` inside parentheses as unary plus; keep `a + b` on one line.
- Tests were seen failing by breaking: replace guard, vault template lookup, draft mark, detailed
  mode, saving on send.
- 2026-12-09 review (reviewer role), fixed with tests seen failing: a failed PDF save at Send
  returns the numbered file (`not_sent`) so Send retries from where it is; a retry replaces its
  own leftover PDF (file named with its number) and keeps another invoice's; Send is disabled
  while the preview has a mistake; a logo that isn't an image or doesn't decode is left out;
  a sent invoice keeps its template and layout and its export is the saved file; tax summary
  words come from `labels` with `category` and `rate` as fields; the data shape is pinned
  (`pdf/tests/data-v1.json`); `.pdf` is appended, never replacing a dotted name's last part.
- Moved out of scope: "Save PDF again" for a sent invoice; custom fields on the PDF.
- Open (nit): a sent invoice's preview re-renders with today's date format if the client's
  changed; its export and saved file are unaffected.
