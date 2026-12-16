# 0025 Email: accounts in the vault, templates as Markdown, send order
Status: Accepted
Date: 2026-12-09

**Context:** F011 sends invoices by email (decision 0005: SMTP, passwords in the keychain). It
needs a home for account settings, a template format with a subject, and an order of steps that
never leaves an invoice marked sent without the email, or emailed without being marked sent.

**Options:**
- Accounts: in `vault.toml`; in the per-machine app config; in each company's file.
- Templates: Markdown with TOML front matter (`+++`); plain text with a `Subject:` first line;
  HTML files.
- Order: number, PDF, email, mark sent; or mark sent, then email.

**Decision:**
- **Accounts** in `vault.toml` as `[[email_accounts]]` (id, name, email, from_name, host, port,
  security `starttls` | `tls` | `none`, username, bcc_self). A second machine needs only the
  password. `none` is allowed only for a server on this computer (tests, local relays).
  A company's `[sending].account` picks one, a client's `[email].account` overrides it; with
  neither, the first account. Optional keys, no format bump: older versions keep them (0013).
- **Passwords** only in the OS keychain, service "Duly SMTP", user `<username>@<host>`. The vault
  never holds one; a debug build with `AGENT_SECRETS=<file>` uses that file instead (tests, e2e).
- **Templates** `templates/email/<name>.md`: TOML front matter with `subject`, then a Markdown
  body; placeholders in both. Chosen client `[email].template` → company
  `[sending].template` → `default` (bundled). The email is HTML from the Markdown (raw HTML in it
  is shown as text) plus the same text as the plain alternative; the company's logo (PNG or JPEG)
  goes on top and its `signature.png|jpg` at the bottom, inline. SVG isn't shown by mail apps.
- **Order** at "Send email": number → PDF saved → email sent → marked sent with an `emailed`
  history entry (to, cc, message id). The email goes out outside the vault lock. If sending
  fails, the invoice is numbered, not sent, its PDF saved, and Send tries again (its own PDF is
  replaced). Once the server accepted the email, the invoice is marked sent even if it changed on
  disk meanwhile: the email can't be taken back, so the record must say so.
- The email is written before sending, with the number the invoice will get. If it gets another
  one (the first of a new series, asked at Send), it is numbered and the email stops, to be
  checked and sent again.
- Without an account: "Prepare email" copies the message, shows the PDF in Finder and opens the
  mail app with To and Subject; "I sent it myself" then marks it sent.

**Why:** the vault is the user's data on every machine; Markdown is readable, editable in any
editor and gives both HTML and text; the order keeps the vault's record true to what happened.

**Consequences:** no copy in the Sent folder: `bcc_self` sends one to the account's own address
(IMAP later). Microsoft accounts need OAuth (later). A crash between the server accepting and the
record being written leaves an emailed invoice marked not sent (rare; "I sent it myself" fixes
the record, the BCC copy shows it went).
