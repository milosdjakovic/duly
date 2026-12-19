# PDF rendering

## Engine
- Typst 0.15 embedded as a Rust library (`crates/core/src/pdf.rs`, decision 0024): our own small
  world with one template, `/data.json`, the company's logo, and bundled Inter
  (`crates/core/fonts/`, OFL). No packages, no system fonts: the same output on every OS.
- The preview is the same document rendered to PNG pages (`typst-render`), shown as images.
- `pdf/data.rs` builds the data: every amount and date written out by Rust (the editor's values,
  no second rounding), labels, parties, lines, tax summary and notes, payment fields, blocks by
  placement, `draft` (a "DRAFT" mark across the page), `version` (now 1).
- `pdf/invoice.rs`: template choice, the render of an invoice from the vault, output path, export.

## Template data (`/data.json`, version 1)
A contract with the user's own templates: fields are added freely; renaming or removing one needs
a decision and a new `version`. `crates/core/src/pdf/tests/data-v1.json` pins the shape (a test
fails when it changes). Templates compile with Typst 0.15.1 (pinned in `Cargo.toml`): a Typst
upgrade is a template-compatibility change.
- `version`, `mode` (`simple` | `detailed`), `draft` (bool), `paper` (a Typst paper name, `a4` |
  `us-letter`: the company's, or for an issued invoice the one it was issued on), `labels` (every printed word:
  invoice, draft, number, issue_date, supply_date, period, due_date, from, to, description,
  quantity, unit, rate, tax, amount, subtotal, total, payment, reference, tax_summary, vat,
  no_vat, on, corrects, quote, quote_number, valid_until, credit_note, credit_note_number), in the
  client's language (see Languages); a credit note's or quote's `invoice` and `number` labels are
  its own, and a quote's `due_date` is `valid_until`
- `language`: for Typst's `lang` (`en`, `sr`), the first part of the client's language
- `number`, `issue_date`, `supply_date` (only when it differs or there's a period), `period`
  ("01/12/2026 – 04/12/2026"), `due_date` (none on a credit note), `corrects` (a credit note:
  the number of the invoice it corrects), `currency`; dates in the client's or vault's format,
  amounts, rates and quantities in their number format
- `from`, `to`: `name`, `address` [lines], `ids` [{label, value}], `email`
- `logo`: a file name for `image()`, or none
- `lines` [{description, quantity, unit, rate, tax ("20%"), amount}], all written out
- `tax_summary` [{label, category, rate, base, tax}], `subtotal`, `tax`, `total`, `tax_notes` [text]
- `payment` [{label, value}], `notes`
- `blocks`: {from, to, before_lines, after_lines, payment, footer} each [{heading, text, fields}]

## Templates
- Live in the vault: `templates/pdf/<name>.typ`. The app's own `default`
  (`crates/core/src/pdf/default.typ`) is used when the vault has no file of that name; copy it to
  change it. A template with a mistake shows Typst's error (with its line), never another look.
- Template chosen by: invoice `template` → client `[pdf].template` → `defaults.pdf_template` → `default`.
- The default template copies the layout the first user already sends:
  - logo top left, "INVOICE" title
  - number, issue date, date of supply (or service period; only when it differs) and due date top right
  - FROM / TO columns: name, labeled ID fields, address lines
  - summary table, TOTAL, payment details (the chosen account's fields in two columns, and the
    invoice number as the reference to quote; none on a credit note)
- The default template's look is one `theme` table at its top (font, sizes, colours, rules,
  spacing) and four text styles made from it: `title`, `caption` (every section heading and the
  table's head, in capitals), `muted` (a label before its value) and body text. Nothing else
  sets a size or a colour, so a later theme setting changes only the table. Every section starts
  at the page's left edge (the table has no outer padding); one rule closes the lines, the total's.
- **Simple mode**: description + price only (like the current invoices).
  **Detailed mode**: qty, unit, rate, tax, amount. Chosen per client or invoice.
- The invoice's blocks (`vault-format/blocks.md`) are rendered at their placement: `from`, `to`,
  `before_lines`, `after_lines`, `payment`, `footer`, in `order`. Custom fields with
  `show_on_pdf` are not printed yet (they need a place in the snapshot first; planned).
  VAT notes come from the tax codes used on the lines (`vault-format/tax.md`), printed once each;
  detailed mode also prints the tax summary per category and rate. No legal text in templates.

## Output
- Sending saves the PDF at the output path, then marks the invoice sent; the path goes into its
  history (`pdf_saved`). A file already there is kept and the new one gets " (2)".
- Export PDF writes a copy to a folder the user picks (remembered per machine), named by number
  (`as-38-2026.pdf`) or for a draft `draft-<client>.pdf`; an existing file is replaced only on request.
- Path pattern with placeholders: client `[pdf].output`, else `defaults.pdf_output`, else
  `{{vault}}/output/{{identity.slug}}/{{year}}/{{invoice.number_slug}}.pdf`; relative paths are
  inside the vault; values are made file-safe and `..` can't climb out. E.g.
  `{{vault}}/output/{{identity.slug}}/{{year}}/{{invoice.number_slug}}.pdf` or an outside folder
  such as `…/My Drive/{{year}}/Fakture/{{client.slug}}-{{year}}-{{seq}}.pdf`.
- The PDF of a sent invoice is never regenerated: its export is the saved file. Saving it again
  (e.g. after a template fix) is planned, with a question first.
- A sent invoice keeps its `template` and `mode` (written when it gets its number), and its
  paper (`snapshot.paper`; none, from before v5, is A4).
- The default template sets its page from `paper`. A template copied into the vault before it had
  `paper` keeps the size it names.

## Languages (#10)
- `pdf/labels.rs`: the words, English and Serbian (Latin) built in. `templates/pdf/labels/<language>.toml`
  in the vault gives any word (keys as in `labels`, a statement's under `[statement]`) for any
  language, over the built-in ones; a word it leaves out stays the built-in language's, else
  English. A value that isn't text stops the PDF with a message naming the file.
- `language.rs`: the language, date format and number format (`Style`): a sent invoice's snapshot,
  else the client's, else the vault's (`product/behaviour/languages.md`).
- A sent invoice keeps its `snapshot.language`, `date_format` and `number_format`.

## Client statement (#9)
- `pdf/statement.rs`: a client's sent invoices with something still owed (not drafts, not credit
  notes), from one of the user's companies, the earliest due first. `companies` lists the companies a
  client owes to, one statement each.
- Template: `templates/pdf/statement.typ` in the vault, else the app's `pdf/statement.typ`.
- Data (`version` 1): `paper`, `language`, `labels` (the statement's words, `[statement]` in a
  labels file), `date`, `from`, `to`, `logo` and `payment` as the latest open invoice printed
  them; `rows` [{number, issue_date, due_date, total, owed, currency, late ("64 days" or none)}];
  `totals` [{currency, owed, late (or none)}]. Dates and amounts in the client's formats of now.
- Saved by the Clients list's Statement PDF into a folder the user picks, as
  `statement <client> <date>.pdf`, never replacing a file there.

## Testing
`crates/core/src/pdf/tests.rs` renders fixture invoices and checks the page text and page count.
`DULY_PDF_OUT=<folder> cargo test pdf::` also writes the PDFs and PNG pages there to look at;
look at them whenever the template changes.
