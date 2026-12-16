# 0015 Invoice content as blocks; no legal text hard-coded
Status: Accepted
Date: 2026-12-07
Note: amended by 0017 (VAT wording moved to tax codes)

**Context:** Invoices to foreign clients need legal wording (e.g. why Serbian VAT isn't charged), and
the exact wording depends on the issuer's VAT status, the client's country, the accountant and
changing law. v1 had `note_groups` (one note per country group) and free `notes` on clients. The
user asked for something correct and flexible ("finances can be weird"), possibly custom data objects.

**Options:**
- Hard-code wording per country: wrong as soon as the law, status or accountant differs.
- Keep note groups + free notes: one text per group, no fields, no placement, no per-currency rules.
- Blocks: named pieces of content (text and/or labeled fields), placed anywhere on the PDF, chosen
  by rules (country group, country, currency, identity, client, tag, invoice kind) or by hand.

**Decision:** blocks (`docs/vault-format/blocks.md`), format v2, feature F031.
- Legal wording ships only as **presets**: editable starting points marked "confirm with your
  accountant", copied into the vault when chosen, with a `source` note of who confirmed it.
- Invoices snapshot their rendered blocks; editable until sent, locked after.
- `[country_groups]` in `vault.toml` replaces `[[note_groups]]`; migration v1 → v2 converts each
  note group into an `auto` block for that group.

**Consequences:** templates never contain legal text; any missing "field" can be a block (with
placeholders and fields), so there's no blocker; F031 is the first real migration.
