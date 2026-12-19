# Languages settings screen

Issue: #17
Outcome: Done. Settings → Languages edits the defaults and each language's words; checked in light and dark.
Spec: docs/product/behaviour/languages.md, docs/vault-format/README.md

## Problem

What a client receives follows their language (#10), but the vault's defaults (`language`,
`date_format`, `number_format` in `vault.toml`) and the words a PDF prints
(`templates/pdf/labels/<language>.toml`) can only be changed by editing files by hand. Nobody
finds the label keys without reading the code.

## What changes

A new Settings tab, Languages:

- **Defaults:** the language, date format and number format every client gets unless their own
  says otherwise, each with how it prints.
- **Languages:** English and Serbian, then each language the vault has a labels file for. Opening
  one shows every word an invoice, quote, credit note and statement prints, in two groups. A blank
  field keeps the built-in word, which it shows as its placeholder; only the words typed in are
  written to the file, and keys Duly doesn't know are kept.
- **Add language:** a code such as `de` or `fr-CH`; it starts blank with English as the
  placeholders, and once saved it is in the client form's language list.
- **Built-in words / Delete language:** removes the labels file (to the vault's trash), so a
  built-in language prints its own words again and another language is gone.
- Saving checks the file hasn't changed since it was read, as the other settings tabs do.

## Out of scope

- Email templates per language: the Email tab already edits templates; `<name>.<language>.md`
  stays a file the user adds.
- The app's own screens in another language.
- No vault format change: the files and keys are those of v8.

## Done when

- LANG-08 to LANG-10 have tagged tests, seen failing first, in the core and the UI.
- An e2e flow sets a word, checks the labels file it writes, and puts it back (the PDF printing it is checked in the core test).
- The tab is checked in light and dark.
