# Company VAT switch with its invoice note

Issue: #16
Outcome: Done, "In the VAT system" on a Serbian company sets its codes, its note edited beside it; presets in English
Spec: docs/product/behaviour/tax.md, docs/vault-format/tax.md

## Problem

A company's tax is set by picking two tax codes, one for clients at home and one for clients
abroad. That needs knowing what a tax code is, while the question people actually ask is "is my
company in the VAT system?". The note that explains a missing VAT is only editable in Settings →
Tax, away from the company. The Serbian presets print a Serbian sentence on otherwise English
invoices, which no rule requires, and the note for services abroad cites Article 12 without its
paragraph 4.

## What changes

- The company's Tax section starts with **In the VAT system**, a switch, where the company's country
  has presets for it (Serbia today):
  - off: every client gets the "not in the VAT system" code;
  - on: clients at home get the standard rate, clients abroad the "services abroad" code.
  Flipping it adds any of those codes missing from tax.toml and sets the two codes below it.
- Under it, **the note** of the code that explains the missing VAT (off: for every client; on: for
  clients abroad), editable in place and saved with the company. Empty prints nothing.
- The two code pickers stay, under the switch, for anything the switch doesn't cover. Codes set by
  hand that differ from the switch's pair leave the switch showing what home clients get.
- Serbian preset notes in English only: "Not registered for VAT." and "VAT not charged: place of
  supply outside Serbia (Article 12(4), Serbian VAT Law)."
- Sent invoices are unchanged: each keeps the tax and note it was sent with. Drafts follow.

## Out of scope

- A vault field for VAT registration: the switch is a shortcut over the codes (decision).
- Switch presets for other countries; they keep the two pickers.
- Changing notes already copied into a vault's tax.toml, other than by editing them here.

## Done when

- TAX-20 to TAX-22 pass as tests seen failing first (Rust for the presets, vitest for the form).
- An e2e flow flips the switch on and off, edits the note, issues a draft and checks its PDF text;
  screenshots in light and dark.
- The gate passes.
