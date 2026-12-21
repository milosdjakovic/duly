# Decisions

| # | Decision | Status |
|---|---|---|
| 0001 | Tauri 2 over GPUI | accepted |
| 0002 | Svelte 5 + shadcn-svelte behind our own UI layer | accepted |
| 0003 | Vault of plain TOML files; no database as source of truth | accepted |
| 0004 | Typst for PDF rendering | accepted |
| 0005 | Email via SMTP, secrets in OS keychain, OAuth later | accepted, amended by 0031 |
| 0006 | Escape hatches everywhere | accepted |
| 0007 | Own agent workflow instead of OpenSpec / Spec Kit | accepted |
| 0008 | App config in OS config folder; vault visible and user-chosen | accepted |
| 0009 | Money as integer minor units | accepted |
| 0010 | Sent invoices are immutable snapshots | accepted |
| 0011 | Generated invoices are drafts; automatic sending is opt-in | accepted, amended by 0031 |
| 0012 | Native macOS window controls; light and dark mode from the system | accepted |
| 0013 | Unknown keys travel with their record or list item (`extra`), not re-matched at save | accepted |
| 0015 | Invoice content as blocks with rules and editable presets; no legal text hard-coded | accepted, amended by 0017 |
| 0016 | Issue date as a layered rule, with a number-order warning for backdated invoices | superseded by 0018 |
| 0017 | Tax as data: tax codes with EN 16931 categories; VAT notes generated from them | accepted |
| 0018 | Date of supply separate from issue date; catch-up invoices issued today | accepted |
| 0019 | App flows: component tests plus the verifier, no WebDriver for now | accepted |
| 0020 | Tax status per company; registration threshold as data; country specifics only in presets | accepted |
| 0021 | Agents use the installed app through a CLI and MCP server; vault history in git kept outside the synced folder | accepted |
| 0022 | Invoice numbers: a series per client with a 2–4 letter prefix, reset yearly (`AP-01/26`) | accepted |
| 0023 | Invoice flow: Draft, then Send (number, PDF, email or "sent it myself"), then Sent; Export PDF to a chosen folder | accepted |
| 0024 | PDF: saved to the output path when sent, Export for copies; preview as page images | accepted |
| 0025 | Email: accounts in vault.toml, passwords in the keychain, Markdown templates, send order | accepted |
| 0026 | A company's tax: home and abroad codes; an invoice-wide code; the VAT limit on Overview | accepted |
| 0027 | First releases: unsigned installers from CI, updates by hand | accepted |
| 0028 | Going public: a fresh repository, v0.1.0 without installers | accepted |
| 0029 | VAT limits: counted by payments, several per company, no exchange rates | accepted |
| 0030 | Agents import past invoices: a checked CSV, the highest access, each step in the history | accepted |
| 0031 | A vault server later (sending, git history, passkeys), then web and mobile; Tauri kept out of the core now | accepted |
| 0032 | Ports and adapters: the core talks to the outside only through its own interfaces | accepted |
| 0033 | Dropdowns are frosted glass: one `glass` utility, the window stays opaque | accepted |
| 0014 | Tool-neutral agent files: AGENTS.md and `.agents/`; `.claude/` only points there | accepted |
| 2026-12-16-1423-adopt-the-project-flow | New work follows the project flow: issues, `flow start`/`finish`, `changelog.d`; `work/` is the record of F001–F049 | accepted |
| 2026-12-17-1249-the-vat-switch-is-a-shortcut-over-the-co | The company's "In the VAT system" switch sets its tax codes; no field of its own; its note edits the code's note | accepted |
| 2026-12-21-1456-sign-in-sending-send-only-provider-apis | Google and Microsoft accounts sign in (PKCE, loopback) and send through the Gmail API and Graph with send-only scopes; built-in client IDs, an account's own wins | accepted |

New decision: `flow decide "title"`. Superseding one: set the old one's status to `Superseded by <its file name>`.
