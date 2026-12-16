# Paper size setting

Issue: #14
Outcome: Done. A company's PDF section chooses A4 or US Letter; sent invoices keep their paper; format v5.
Spec: docs/vault-format/identity.md, docs/vault-format/invoice.md, docs/vault-format/README.md, docs/architecture/pdf.md, docs/product/behaviour/companies.md, docs/product/behaviour/pdf.md

## Problem

Every invoice PDF is A4, since the default template fixes `paper: "a4"`. A company billing
clients in the US or Canada sends invoices that print shrunk or cut off on Letter paper, and
there is no way to change it short of copying and editing the template.

## What changes

- A company has a paper size, A4 or US Letter, chosen in its settings. A4 when not set.
- It is stored in the vault with the company, `paper = "a4" | "us-letter"` in `identity.toml`, so
  every machine makes the same PDF. This is a format change: `format_version` 5, with a v4 file
  read unchanged as A4.
- The template data gets `paper`, the Typst paper name (`"a4"`, `"us-letter"`). The default
  template sets its page from it; a vault's own template may use it or set its own.
- A sent invoice keeps the paper size it was sent with: changing the company's setting changes
  drafts and new invoices only, as for every other company detail (PDF-07).
- The default template's layout is checked on Letter: the header, the columns and a long
  invoice that runs onto a second page.

## Out of scope

- Other sizes (Legal, A5). Added when someone asks.
- A paper size per client or per invoice.
- Margins or any other page setting.

## Done when

- A company set to US Letter makes Letter PDFs (612 × 792 pt), in the preview and the exported
  file; one left unset makes A4, as now.
- A sent invoice's PDF is unchanged after the company's paper size changes.
- A v4 vault opens and reads as A4; the setting round-trips through `identity.toml`.
- `data-v1.json` pins the new field, and e2e covers choosing the setting and the Letter preview.
- The gate passes.
