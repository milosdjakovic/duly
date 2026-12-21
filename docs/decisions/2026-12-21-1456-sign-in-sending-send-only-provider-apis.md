# Sign-in sending: send-only provider APIs and built-in client IDs

Status: Accepted
Date: 2026-12-21 14:56

## Context

Decision 0005 chose SMTP with app passwords and left OAuth for later. Gmail's app passwords need
2-Step Verification and a trip through Google's settings, and Microsoft accounts are dropping
password SMTP (#6). Signing in with Google or Microsoft needs an OAuth client registered with
each, and a choice of what the sign-in allows.

## Decision

- **Send-only, through the providers' APIs.** A Google account asks for `gmail.send` and sends
  through the Gmail API; a Microsoft account asks for Graph's `Mail.Send` and sends through
  `sendMail`. Both take the message as built (Bcc kept, as they have no envelope) and keep it in
  Sent themselves, so these accounts never save a copy over IMAP.
- **Duly's own client IDs, built in, each account able to use its own.** Release builds carry
  them from CI secrets (`DULY_GOOGLE_CLIENT_ID`, `DULY_GOOGLE_CLIENT_SECRET`,
  `DULY_MICROSOFT_CLIENT_ID`). An account's `client_id` wins, its secret kept in the keychain. A
  build without one asks for the account's own.
- **Desktop flow:** OAuth 2 with PKCE in the system browser, answered on a loopback port;
  the refresh token in the keychain under `<provider>:<address signed in as>`, a fresh access
  token before each email.
- Settled with the user.

## Consequences

- No password or server to enter; Duly can't read the mailbox.
- Two sending paths: SMTP for password accounts, HTTPS for signed-in ones, behind the same
  `Mailer` port.
- Until Google verifies Duly, its sign-in shows an "unverified app" warning and admits 100 users;
  verification for `gmail.send` (a sensitive scope) needs a privacy policy and Google's review,
  not a security assessment.
- Google's client secret for a desktop app isn't secret in practice: it ships in the binary, as
  Google expects for installed apps; PKCE protects the sign-in.

## Rejected

- **SMTP and IMAP with XOAUTH2:** one path for every account, but Gmail needs the full-mail scope
  ("read, compose, send and permanently delete all your email"), which for public use requires a
  paid security assessment.
- **Each user registering their own client only:** no review ever, but a 15-minute setup in
  Google Cloud or Entra for everyone. Kept as the escape hatch instead.
