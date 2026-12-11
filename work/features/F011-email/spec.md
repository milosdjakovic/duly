# F011 Email

## Goal
I add my email account once (Gmail, iCloud, Fastmail or any SMTP server), and Send emails the
invoice with its PDF from my own address, from a template with placeholders I can edit before it
goes, and records that it was emailed. Without an account I can still prepare the email myself.

## Approach
SMTP with `lettre`, passwords in the OS keychain with `keyring`, templates as Markdown with TOML
front matter turned into HTML and text with `pulldown-cmark` (decision 0025, after 0005).
Alt: OAuth APIs (app review, later); the mail app via `mailto:` (can't attach files: the fallback).

## Scope
- Accounts in Settings → Email: add with presets (Gmail, iCloud, Fastmail, Other), edit, remove;
  password saved to the keychain only; "Send a test email" to the account's own address.
- Which account: client `[email].account` → company `[sending].account` → first account.
- Templates: bundled `default`; `templates/email/<name>.md` in the vault wins; chosen client
  `[email].template` → company `[sending].template` → `default`. Placeholders in subject and
  body; a template mistake (bad front matter) is shown with its file.
- The Send dialog: To, Cc, Bcc from the client's `[contacts]`, subject and message from the
  template, all editable; Email and PDF previews; "Send email" and "I sent it myself".
- Send email: number → PDF saved → email (HTML + text, PDF attached, logo and signature inline,
  BCC to myself when the account says so) → marked sent with an `emailed` history entry.
  A failure says why and leaves the invoice not sent; Send tries again.
- No account: "Prepare email" (copies the message, shows the PDF in Finder, opens the mail app
  with To and Subject), then "I sent it myself".

## Out of scope
- Reminders and credit-note emails (F012 and later) · batch sending (catch-up, later)
- OAuth for Gmail and Microsoft, IMAP copy to Sent (later) · editing templates in the app (later)

## Scenarios
MAIL-01 … MAIL-10 (docs/product/behaviour/email.md, new)

## Acceptance
- [x] An email sent to a local test server has the PDF attached, the HTML and text parts, the
      right From, To, Cc and Bcc, and the invoice records it (Rust test and e2e).
- [x] A test email reaches the test server (Rust test and e2e).
- [x] No password is in the vault after adding an account (Rust test greps the vault folder).
- [x] A failed email leaves the invoice numbered, not sent, with its PDF; sending again works.
- [x] `scripts/agent/check.sh` passes; e2e flows for settings and sending pass, light and dark.

## Review focus
- A password reaching the vault, a log, an error message or the UI after it was saved.
- An email sent twice, or an invoice marked sent without its email (order, retries, lock).
- Header injection: a newline in a subject or address from a record.
- Placeholder values breaking the HTML (they are text, never markup).
- The UI freezing while the SMTP server is slow (sending must not hold the vault lock).

## Plan
- [x] 1. Accounts: model, keychain, SMTP sending, test email, Settings → Email with presets.
- [x] 2. Invoice email: templates, choice, placeholders, HTML and text, logo and signature.
- [x] 3. Send dialog: compose, previews, Send email, I sent it myself, Prepare email.
- [x] 4. e2e with a local SMTP server, review, docs.

## Docs to update
- docs/architecture/email.md, overview.md; vault-format README (vault.toml), identity.md, client.md,
  templates; behaviour email.md; decision 0023's button wording.
