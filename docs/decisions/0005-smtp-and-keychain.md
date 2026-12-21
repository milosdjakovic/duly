# 0005 Email via SMTP with secrets in the OS keychain; OAuth later
Status: Accepted
Date: 2026-12-06
Note: amended by 0031 (on a vault server, secrets go to its own encrypted store) and by
2026-12-21-1456-sign-in-sending-send-only-provider-apis (Google and Microsoft sign in, #6)

**Options:** SMTP with app passwords; OAuth (Gmail API, Microsoft Graph); opening the user's mail app.
**Decision:** SMTP (`lettre`) with app passwords first; passwords in the OS keychain (`keyring`).
OAuth (Gmail, Microsoft) later. Fallback: "Prepare email" (reveal PDF, copy text, open mail app).
**Why:** Works with almost every provider today without app review. `mailto:` can't attach files.
**Consequences:** No copy in the Sent folder (BCC-self option; IMAP APPEND later). Microsoft
accounts need the OAuth feature to work.
