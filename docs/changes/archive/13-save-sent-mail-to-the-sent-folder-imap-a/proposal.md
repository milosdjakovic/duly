# Save sent mail to the Sent folder (IMAP APPEND)

Issue: #13
Outcome: Done. An account can save a copy of what it sends to Sent over IMAP; vault v6.
Spec: docs/product/behaviour/email.md, docs/vault-format/README.md, docs/architecture/email.md

## Problem

Invoices emailed from the app go out over SMTP, which keeps no copy: they don't show in the mail
account's Sent folder, so the sent mail in the user's own mail app is incomplete. The only
workaround is "Send me a copy (as Bcc)", which lands in the inbox instead.

## What changes

- An email account can **save a copy to Sent**, off by default. Turned on, every email the app
  sends through it (invoice, several invoices together, reminder, test email) is appended to the
  account's Sent folder over IMAP, the same message that went, marked read.
- The IMAP server defaults to the SMTP server with `smtp.` changed to `imap.`, port 993 over TLS;
  both can be set. The folder is the one the server marks as Sent, else "Sent"; it can be named.
- The same user name and keychain password as for sending.
- A copy that can't be saved never undoes the send: the invoice is sent and the screen says the
  copy didn't save and why. The test email reports it, so the setting can be tried.
- Gmail saves its own copy of what goes through its SMTP: its preset says so, and leaves it off.
- Vault format v6: `save_to_sent`, `imap_host`, `imap_port`, `sent_folder` on `[[email_accounts]]`.

## Out of scope

- Reading mail, or anything else over IMAP.
- OAuth sign-in (#6).
- Folder names outside ASCII typed by hand (the server's own Sent folder is found as it names it).

## Done when

- MAIL-17 to MAIL-19 pass as tests seen failing first: the IMAP adapter against a test server,
  the core's send-then-copy, the account form.
- An e2e flow sends an invoice with the copy on and finds it in a local IMAP sink; screenshots of
  the account form in light and dark.
- The gate passes.
