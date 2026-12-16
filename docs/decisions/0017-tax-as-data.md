# 0017 Tax as data: tax codes with standard categories; VAT notes generated
Status: Accepted
Date: 2026-12-07
Note: amends 0015 (VAT wording is no longer a block)

**Context:** 0015 made VAT wording a block of text. Text doesn't say what it means: the app can't
check that a "VAT not charged" note matches lines that charge no VAT, reports can't total by tax
treatment, and e-invoicing (F026) would need the data re-entered.

**Options:** VAT notes as blocks (0015); tax rates only (v1 draft); tax codes carrying the
EN 16931 category, rate, optional exemption code and the note.

**Decision:** tax codes (`docs/vault-format/tax.md`). Every line has one (line → service → schedule
→ client → matching rule → default). The invoice snapshots line codes and a per-category summary;
the PDF prints each used code's note once. Wording ships only as presets marked "confirm with your
accountant". Blocks remain for all other content.

**Consequences:** `tax.toml` replaces the draft `[[tax_rates]]` in services; consistency warnings
(category vs rate vs note); tax reports (F018) and e-invoicing (F026) read the same data.
F007 builds tax codes with services.
