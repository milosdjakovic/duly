# F044 Email templates in the app, and a placeholder picker

## Goal
Edit the invoice and reminder emails in the app and see the email as it will arrive; put a
placeholder into any field that takes them from a list, by a button at the label or by typing "/".

## Approach
- Templates stay files (`templates/email/<name>.md`, decision 0025); Settings gets an Email
  templates tab that reads and writes them, with a preview built by the same code that sends.
- The picker is part of `$lib/ui` Input and Textarea (`placeholders` prop), so every field gets
  the same thing. The list comes from Rust (the catalog plus the vault's custom fields).
- Rejected: a rich editor with chips (the text must stay the file's text); a picker per screen.

## Scope
- Settings → Email templates: the invoice email (`default`), reminder 1 and 2, and my own
  templates; subject and message with the picker; the preview (subject, HTML with logo and
  signature) filled in from a recent invoice, or from examples when there is none; warnings for
  placeholders that don't work; Save writes the file; "Use the app's" for a changed built-in;
  a new template by name; deleting my own unless a client or company uses it.
- Picker: "Placeholder" button at the label opens a searchable, scrollable list; "/" in the field
  opens the list inline, typing after it searches; Enter or a click inserts `{{key}}` in place of
  "/" and what was typed; Space, Esc or no match closes it and leaves the text.
- Fields that take placeholders get it: invoice number patterns, service and schedule line text,
  block text, the email templates' subject and message. Not the Send dialog: its text is already
  filled in and sending doesn't fill it again (a value is never read as a placeholder), so a
  placeholder there would go out as written.

## Out of scope
- PDF template editing; per-language templates (a client picks a template already).

## Scenarios
MAIL-11 .. MAIL-13 in docs/product/behaviour/email.md; PH-08 .. PH-10 in placeholders.md.

## Acceptance
- [x] Templates tab: edit, preview, save, reset, new, delete (Rust + vitest + e2e with shots).
- [x] Picker: button list inserts at the caret; "/" opens, filters, inserts; Space/Esc keep text.
- [x] Picker on the fields listed in Scope.
- [x] `scripts/agent/check.sh` passes.

## Review focus
- "/" in path-like or date-like text ("07/09", "a/b") must not get in the way: no match closes.
- Esc in the inline list must not close the dialog the field is in.
- Saving a template keeps TOML valid whatever the subject holds (quotes, backslashes).
- A deleted template that a client names would break sending: refused.

## Plan
- [x] 1. Rust: placeholder list command; templates list/save/reset/delete; template preview.
- [x] 2. `$lib/ui` picker in Input and Textarea, with tests.
- [x] 3. Email templates tab.
- [x] 4. Picker on existing fields.
- [x] 5. Docs, e2e, check, commit.

## Docs to update
- docs/product/behaviour/email.md, placeholders.md; docs/architecture/email.md; vault-format README (no format change).

## Checked
- Rust: list, save (front matter kept, quotes and line breaks), put back, new, delete refused while
  in use, preview from an invoice or examples, the picker's list (mutation-checked).
- Vitest: picker (label list, "/", Space, Esc in a dialog), Templates screen (mutation-checked).
- e2e `email templates`: "/" and the label's list, "07/09" kept, preview, saved file; shots looked
  at in light and dark.
- Dropped: placeholders in the Send dialog (its text is final; see Scope).
