# The VAT switch is a shortcut over the company's tax codes

Status: Accepted
Date: 2026-12-17 12:49

## Context

A company's tax is two code pickers, home and abroad (0026). The question people ask is simpler:
"is my company in the VAT system?". For a Serbian company the answer decides everything: out of
VAT, no VAT for anyone and an optional note; in VAT, 20 % at home and no VAT abroad with a note
giving the reason (Article 12(4)), which the invoice must carry.

## Decision

- The company form shows **In the VAT system**, a switch, where the country's presets name a pair
  for it (`TaxPresets.vat_switch`: the "off" code, and the "on" codes for home and abroad).
- The switch writes nothing of its own: off sets `tax` to the off code and clears `tax_abroad`; on
  sets `tax` and `tax_abroad` to the on pair. Missing codes are copied from the presets first.
- Its state is read back from the codes: on when clients at home get a standard-rate (`S`) code.
- The note under it is the `note` of the code that explains no VAT, edited in place and written to
  tax.toml when the company is saved.

## Consequences

- No vault format change, and the two pickers keep working for every other case (escape hatches).
- A note edited on one company changes that code for every company using it, as in Settings → Tax.
- Only countries with a preset pair get the switch (Serbia now); others keep the pickers.

## Rejected

- A `vat_registered` field on the company: a second source of truth beside the codes, which could
  disagree with them, and a format bump for something the codes already say.
- Replacing the pickers with the switch: the per-client, reduced-rate and other-country cases
  still need them.
