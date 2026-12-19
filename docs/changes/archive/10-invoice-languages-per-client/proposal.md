# Invoice languages per client

Issue: #10
Outcome: Done. The PDF, numbers and built-in emails follow the client's language (English and Serbian built in, labels files for others); vault format 8.
Spec: docs/product/behaviour/languages.md, docs/vault-format/client.md, docs/vault-format/README.md, docs/architecture/pdf.md

## Problem

A client already has a `language` and a `date_format`, but they only change how dates print. The
PDF's words (INVOICE, Due date, TOTAL) are always English, amounts always print as 1,234.50 on the
PDF, the built-in emails are English, and an email for several invoices ignores the client's dates.
Neither setting can be changed in the app: only by editing the client's file.

## What changes

- **The PDF in the client's language:** the invoice, quote, credit note and statement print their
  words in the client's language. English and Serbian (Latin) are built in. Any other language works
  once `templates/pdf/labels/<language>.toml` gives its words. That file also changes the words of
  a built-in language. A word it leaves out stays English.
- **Number format:** a client, and the vault, may set `number_format`, an example such as
  `1.234,56`, `1 234,56` or `1'234.56`. Without one it follows the language: Serbian `1.234,56`,
  others `1,234.56`. It applies to amounts, rates and quantities on the PDF, and to amounts in
  emails.
- **Emails in the client's language:** `templates/email/<name>.<language>.md` is used before
  `<name>.md`. The built-in invoice, quote and reminder emails also come in Serbian.
- **Several invoices in one email:** its dates follow the client's language and date format, like
  every other date.
- **Clients, Invoice settings:** the client form gets Language (the vault's, the
  built-in ones, and any with a labels file), Date format and Number format, each with an example of
  how it prints.
- **A sent invoice keeps** the language and formats it was sent in, as it keeps its layout.
- **Vault format 8:** for `number_format` on a client and in `vault.toml`, and the sent invoice's
  language and formats in its snapshot.

## Out of scope

- The app's own screens in other languages. Only what the client receives changes.
- Cyrillic Serbian built in. A labels file can add it, as it can add any language.
- Different words per company. Words follow the client's language only.

## Done when

- A client with language `sr` gets a PDF with FAKTURA, Datum izdavanja and 1.234,56, and an email in
  Serbian. Scenarios LANG-01 to LANG-07 pass as tests.
- A labels file for `de` gives a German PDF. A word missing from it prints in English.
- The client form sets all three, and checks pass in light and dark. The e2e flow covers it.
