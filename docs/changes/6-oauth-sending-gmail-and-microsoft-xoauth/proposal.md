# OAuth sending: Gmail and Microsoft

Issue: #6
Outcome: Done. Google and Microsoft accounts sign in and send through the Gmail API and Graph with send-only permission; checked against a fake provider in tests and e2e, light and dark.
Spec: docs/product/behaviour/email.md, docs/vault-format/README.md, docs/architecture/email.md

## Problem

Sending needs an SMTP password. Gmail needs an app password, which needs 2-Step Verification and a
trip through Google's settings, and Microsoft accounts are dropping password SMTP altogether.

## What changes

- Settings → Email, Add account offers Google and Microsoft beside the SMTP presets. "Sign in
  with Google" (or Microsoft) opens the browser; once I allow Duly, the account is filled in with
  my address and saved like any other.
- The permission asked is send-only: Gmail's `gmail.send`, Microsoft Graph's `Mail.Send`. Duly
  can't read the mailbox. Sending goes through the Gmail API or Microsoft Graph, and the provider
  keeps the copy in Sent, so "Save a copy to Sent" isn't offered for these accounts.
- The refresh token is kept in the keychain under the account, never in the vault. A sign-in
  Google or Microsoft no longer accepts says so when sending, and "Sign in again" fixes it.
- Release builds carry Duly's own client IDs from CI secrets (`DULY_GOOGLE_CLIENT_ID`,
  `DULY_GOOGLE_CLIENT_SECRET`, `DULY_MICROSOFT_CLIENT_ID`). An account can use its own client ID
  instead (and for Google its client secret, kept in the keychain). A build without one says to
  add your own.
- Vault format 9: `provider` and `client_id` on an email account. Format 8 vaults read as before.

Decided with the user: built-in client IDs that an account can override; send-only permission
over the providers' APIs rather than SMTP and IMAP with full mail access.

## Out of scope

- Registering Duly with Google and Microsoft, and Google's verification: done by the maintainer,
  steps in `docs/architecture/release.md`.
- Other providers' OAuth (Yahoo, Fastmail, Zoho): they keep app passwords over SMTP.
- Reading mail, or anything beyond sending.

## Done when

- MAIL-20 to MAIL-23 pass in core, adapter and UI tests, each seen failing first.
- The adapter signs in, refreshes and sends against a local fake of the providers' endpoints.
- An e2e flow adds a Google account by signing in against that fake, sends a test email through
  it, and checks the vault and the keychain file; screens checked in light and dark.
- A format 8 fixture migrates to 9, and a v9 fixture exists.
