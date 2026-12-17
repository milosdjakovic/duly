# Docs index

One line per doc: what question it answers. Open only what the task needs.

## Product
- `product/overview.md`: what Duly does, for whom, scope and non-goals.
- `product/principles.md`: design rules (escape hatches, user owns data, drafts before sending).
- `product/behaviour/`: what Duly does now, as Given/When/Then scenarios per area, each linked to its test.
- `product/glossary.md`: terms: vault, identity, client, service, schedule, period, line, placeholder.

## Architecture
- `architecture/overview.md`: layers, Rust/UI split, Tauri commands, where code goes.
- `architecture/platforms.md`: why the project is shaped this way: one core, one door (`$lib/api`), shared screens; the road to a vault server, web and mobile (decision 0031).
- `architecture/ports-and-adapters.md`: the core's ports (vault files, history, mail, passwords, changes, settings), their adapters, wiring, and how to add one (decision 0032).
- `architecture/ui-layer.md`: the `$lib/ui` wrapper layer, tokens, lint rule, how to add a component.
- `architecture/storage.md`: VaultStore, file vault, atomic writes, merge rules on save, format versions, conflicts, app config, opening folders and the agent guide.
- `architecture/release.md`: installers from CI, installing unsigned builds, signing later.
- `architecture/testing.md`: test layers (incl. screens with a mocked API; app flows by the verifier, decision 0019), rules, what `test-rules.sh` checks.
- `architecture/pdf.md`: Typst rendering, templates, output paths, simple and detailed layouts.
- `architecture/email.md`: SMTP, keychain, email templates, sending flow, fallbacks, OAuth later.
- `architecture/notifications.md`: the menu bar icon, opening at login, the daily notification of what is due.
- `architecture/scheduling.md`: cadences, periods, catch-up generation, due dates, statuses, dashboard.

## Vault format (the data contract)
- `vault-format/README.md`: folder layout, versioning, general file rules, `vault.toml`. Sample vault: `../fixtures/vaults/`.
- `vault-format/identity.md`: your own companies: details, numbering, payment accounts, logo, signature.
- `vault-format/client.md`: clients: details, IDs, terms, currency, notes, overrides.
- `vault-format/service.md`: price list and per-client rates.
- `vault-format/schedule.md`: recurring billing definitions.
- `vault-format/invoice.md`: invoices, lines, periods, payments, history, statuses.
- `vault-format/custom-fields.md`: custom fields, tags, placeholders.
- `vault-format/tax.md`: tax codes: VAT categories, rates, exemption notes, how a line gets its code, presets.
- `vault-format/blocks.md`: reusable invoice content (payment text, purpose codes), rules for when it applies, presets, country groups.

## Decisions
- `decisions/INDEX.md`: list of decision records with status.

## Work (not docs, but where state lives)
- `../work/STATE.md`: now / next / blockers. `../work/features.json`: all features and status.
- `../work/features/TEMPLATE.md`: spec template (approach, scenarios, acceptance, review focus, plan ledger).
