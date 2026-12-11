# F010 PDF

## Goal
I see an invoice as its PDF at any time (a draft shows the number it will get), sending saves its
PDF where my invoices go, and I can export a copy to any folder I pick.

## Approach
Typst as a Rust library (`typst`, `typst-pdf`, `typst-render`) with our own small World: one
template, the invoice as `data.json`, the company's images, bundled fonts. The preview is the same
document rendered to page images in Rust, so what I see is what the PDF holds on every OS.
Alt: show the PDF in the web view (WebKit shows PDFs, WebView2 and WebKitGTK don't reliably);
`typst-as-lib` wrapper (one more crate pinning Typst's version, little saved).

## Scope
- Rendering: `pdf` module; the invoice's data (version, labels, display strings for money and
  dates, parties, lines, tax summary, totals, payment account, blocks by placement, notes) as one
  JSON object; bundled sans font (Inter, OFL) so output doesn't depend on installed fonts.
- Default template matching the layout in `docs/architecture/pdf.md`: logo, "INVOICE", number and
  dates top right, FROM / TO, lines, total, payment; simple mode (description + amount) and
  detailed mode (qty, unit, rate, tax, amount, tax summary). Blocks at their placement (INV-04).
- Template choice: invoice → client `[pdf]` → company → vault `defaults.pdf_template` → `default`;
  a vault file `templates/pdf/<name>.typ` wins over the bundled one of the same name. A template
  that fails to compile shows Typst's error, and the bundled default is never silently swapped in.
- Mode choice in the invoice editor (Simple / Detailed), defaulting to the client's `[pdf].mode`.
- Preview: "PDF" in the invoice's top bar opens the pages; a draft shows the number it would get.
- Send: the dialog shows the preview; sending saves the PDF to the output path
  (client `[pdf].output` → vault `defaults.pdf_output` → `{{vault}}/output/{{identity.slug}}/{{year}}/{{invoice.number_slug}}.pdf`)
  and says where. Until email (F011) the button reads "Save PDF and mark sent".
- A sent invoice's saved PDF is never rewritten; its export is that file. Its template and
  layout are kept with it.
- Export PDF (decision 0023: any invoice), in the top bar and the list row; asks for a folder
  (native picker, last folder remembered on this machine) and writes `<number-slug>.pdf` there;
  an existing file is not overwritten without asking. A draft's export is marked "Draft" across
  the page and named `draft-<client>.pdf`, so its coming number is never taken for final.
- List: a sent invoice's main action becomes "PDF" (preview); "Show in Finder" for the saved file.

## Out of scope
- Email and its preview (F011) · PDFs for a date range, backup (later export feature)
- Editing templates in the app; system fonts for own templates (later)
- Credit notes on the PDF (F012)
- "Save PDF again" for a sent invoice, with a question first (later)
- Custom fields with `show_on_pdf` on the PDF (need a place in the snapshot; later)

## Scenarios
PDF-01 … PDF-10 (pdf.md, new), INV-04 (invoicing.md).

## Acceptance
- [x] The fixture invoice renders; its text, page count and number match the snapshot (PDF-01).
- [x] Sending saves the PDF to the pattern path (PDF-05); Export writes to the picked folder (PDF-06).
- [x] Simple and detailed modes both render; a long invoice breaks onto a second page with the
      header repeated (PDF-03).
- [x] Every PDF scenario has a passing tagged test; the PDFs looked at, light and dark app themes.
- [x] `scripts/agent/check.sh` passes; e2e flows for preview, send and export.

## Review focus
- Money and dates in the PDF come from the same Rust values as the editor (no second rounding).
- A path pattern with a client name containing "/" or ".." can't write outside its folder.
- Sending when the PDF can't be written (folder missing, disk full): the invoice is not half sent.
- Fonts and images: a missing logo file or an unsupported image format doesn't stop the PDF.
- Unknown keys and the snapshot: rendering a sent invoice uses its snapshot, not today's records.

## Plan
- [x] 1. Typst World, bundled font, `render(data, template) -> pdf bytes / page images`; fixtures.
- [x] 2. Invoice → template data (labels, display strings, placements); default template, both modes.
- [x] 3. Template choice, output path pattern (safe), save on send, export to a folder; commands.
- [x] 4. UI: preview pages, PDF in the Send dialog, Export PDF, mode choice, list actions.
- [x] 5. Verify in the app, review, docs (review fixes with tests; e2e 14/14, light and dark).

## Docs to update
- docs/architecture/pdf.md, overview.md (`pdf` module) · docs/vault-format/invoice.md, client.md
  (`[pdf]`), README.md (`output/`) · docs/product/behaviour/pdf.md (new) · work/STATE.md
