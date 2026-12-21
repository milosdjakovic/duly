# Email

## Sending
- SMTP via `lettre`, from the user's own account.
- Presets: Gmail (`smtp.gmail.com:587`, app password, requires 2FA), Google and Microsoft signed
  in (no password, below), iCloud (`smtp.mail.me.com:587`, app-specific password), Fastmail,
  custom host/port/TLS.
- Accounts in `vault.toml` `[[email_accounts]]`; a company's `[sending].account` picks one, a
  client's `[email].account` overrides it; none = the first (decision 0025).
- `crates/core/src/email/`: `accounts` (load, save, delete, test email), `secrets` (the key an
  account's password is stored under), `outgoing` (an email before it's built, and the address
  rules); sending goes through the `Mailer` port (decision 0032).
- `crates/adapters/src/`: `smtp` (`SmtpMailer`: build and send; blocking, run off the vault lock),
  `keychain` (`AGENT_SECRETS=<file>` in debug builds for tests and e2e), `testserver` (a tiny SMTP
  server for its tests; e2e has `e2e/smtp_sink.py`). Core tests use `testing::Mailbox`.
- Settings → Email (`EmailTab.svelte`) has two sections, Accounts (`EmailSettings.svelte`) then
  Templates (`EmailTemplates.svelte`). An open editor fills the tab and alone owns the shell's guard,
  Save and ⌘S; the palette's "Email templates" opens the tab at Templates (`settingsAnchor`).
- Accounts: add, change, delete; "Send a test email" to the account's own address.
- A copy in Sent (MAIL-17, #13): an account with `save_to_sent` gets each email the app sends
  appended to its Sent folder over IMAP (`crates/adapters/src/imap.rs`, no IMAP library: LOGIN,
  LIST for the `\Sent` folder, APPEND marked `\Seen`, LOGOUT), the same bytes that went
  (`Mailer::send` returns them). `email::deliver` sends, then copies; a copy that fails never
  undoes the send: `IssueResult::SentNoCopy`, a batch row's `note`, the reminder's
  `copy_problem`, and the test email's error say why. TLS always, but plain to a server on this
  computer for an account with `security = "none"` (tests, e2e's `ImapSink`).
- Signed in with Google or Microsoft (#6, MAIL-20 to MAIL-23, decision
  2026-12-21-1456-sign-in-sending-send-only-provider-apis): an account with `provider` has no
  password or server. `crates/adapters/src/oauth.rs` signs in in the browser (OAuth 2 with PKCE,
  answered on a loopback port: `127.0.0.1` for Google, `localhost` for Microsoft), keeps the
  refresh token in the keychain under `<provider>:<address signed in as>`, gets a fresh access
  token before each email (keeping Microsoft's rotated refresh token), and sends the message as
  built, Bcc kept, through the Gmail API (`gmail.send`) or Graph's `sendMail` (`Mail.Send`). Both
  keep it in Sent, so `save_copy` does nothing for them. Client: the account's `client_id` (its
  secret in the keychain under `client-secret:<id>`), else the build's `DULY_*` ones
  (`docs/architecture/release.md`). Commands `sign_in_email` and `cancel_email_sign_in`; the
  form's "Sign in with Google" (or Microsoft). A debug build with `AGENT_OAUTH=<url>` talks to a
  fake there and opens no browser (e2e's `OAuthSink`).
- Privacy: the SMTP greeting is `[127.0.0.1]` and the Message-ID is random at the sender's domain,
  so the computer's name never leaves it. Passwords are stored exactly as typed.
- A sent invoice, or one changed on disk since it was read, is refused before anything is sent.

## Secrets
- Passwords and tokens are stored in the OS keychain (`keyring`): macOS Keychain, Windows
  Credential Manager, Linux Secret Service. **Never in the vault.**
- Non-secret account settings (host, port, user) live in the vault, so a second machine only needs the password.

## Templates
- Markdown files with placeholders in `templates/email/`. Chosen by client → identity → default.
- Each file is `+++` TOML front matter (`subject = "…"`) then the Markdown message; a client's
  `[email].template`, then the company's `[sending].template`, then the bundled `default`.
- The app's own: `default` (the invoice email), `reminder-1` and `reminder-2`; a file of the same
  name in the vault wins.
- Settings → Email, Templates (F044, `email/templates.rs`) lists them with the vault's own, saves
  a file (other front matter keys kept), puts a built-in back by removing its file, makes a new one
  as a copy of the invoice email, and won't delete one a client or company names. Its preview fills
  the edited text in from the latest invoice (else the placeholders' examples) through the same
  `compose_from` and `preview` that sending uses.
- The Send dialog's subject and message are final text: sending doesn't fill placeholders in again,
  so placeholders are edited in templates, not there.
- Rendered to HTML (logo at top, identity signature at bottom) plus a plain-text alternative.
- Values from records are text: in the message their Markdown characters are escaped, raw HTML
  shows as text, and the plain-text part reads them as written.
- Subject is a template too, e.g. `Invoice {{invoice.number}} from {{identity.name}}`.

## Flow
1. Send opens a dialog with tabs Email, Email preview and PDF. The email is filled in from the
   template (`email::invoice::compose`): To, Cc, Bcc from the client's `[contacts]`, subject and
   Markdown message with placeholders; every part is editable. The preview is the HTML in a
   sandboxed frame.
2. Send email (`send_invoice_email`): the account, password and addresses are checked before a
   number is given; then number → PDF saved → the email (HTML + text, PDF attached, logo and
   signature inline) goes off the vault lock → marked sent with `emailed` (To, Cc, Bcc,
   Message-ID) in the history. A refused email or unsaved PDF leaves it numbered, not sent, the
   dialog open; Send tries again and replaces its own PDF. The first invoice of a new series gets
   its number at Send, after the email was written: it stops there and the email is filled in
   again (parts I changed stay mine).
3. I sent it myself: PDF saved, marked sent, no email.
4. A batch send (catch-up, later) shows one confirmation for all, then sends one at a time.

## Known limits
- SMTP doesn't save to the Sent folder. Option: "always BCC myself". IMAP APPEND later.
- Microsoft accounts are dropping password SMTP: they sign in instead (#6).
- Until Google verifies Duly, its sign-in warns of an unverified app and admits 100 users; an
  account can use its own client ID meanwhile.

## Fallback without an account
"Prepare email" (`prepare_invoice_email`): numbers the invoice, saves its PDF (history
`pdf_saved`), shows it in the file manager, copies the message and opens the mail app with a
`mailto:` link (To, Cc, Bcc, subject, message; it can't attach files). It stays Not sent until
"I sent it myself". An agent's background run opens neither.
