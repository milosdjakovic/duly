---
name: pdf-template
description: Use when creating or changing a Typst invoice template, the data passed to templates, or anything under templates/pdf or crates/core/src/pdf.
---
# PDF templates

1. Read `docs/architecture/pdf.md` for the layout, modes and custom-field positions.
2. Templates receive one JSON object (the invoice snapshot plus computed display strings). Changing its
   shape is a breaking change for users' own templates: add fields freely, never rename or remove
   without a decision record and a version field in the data.
3. All visible text that depends on language comes from the data (labels), not hard-coded in the template.
4. Both modes must work: simple (description + price) and detailed (qty, unit, rate, tax, amount).
5. Test with fixture invoices covering: one line; many lines (page break); long names and addresses;
   custom fields in every position; payment account with extra fields; credit note; non-EUR currency.
6. Update the snapshot test outputs and look at the rendered PDFs before accepting new snapshots.
