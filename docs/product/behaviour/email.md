# Email

Sending invoices from my own email account (F011, decision 0025).

### MAIL-01 I add my account once, its password stays in the keychain · auto
Given I add a Gmail account in Settings with an app password
When I save it
Then the account's server, port and address are in the vault, and the password is only in the
system keychain, never in a vault file

### MAIL-02 A test email shows the account works · auto
Given an account
When I send a test email
Then it arrives at the account's own address, or I see the server's reason it didn't

### MAIL-03 The invoice email is filled in from a template · auto
Given a client with "accounts@example.com" to send to and my default template
When I send their invoice
Then To is "accounts@example.com", and the subject and message have the invoice's number, total
and due date filled in; I can change any of them before sending

### MAIL-04 My own template wins · auto
Given `templates/email/default.md` in my vault, or a client whose `[email].template` names one
When I send their invoice
Then the message comes from that template

### MAIL-05 Send email sends it with the PDF and records it · auto
Given a draft invoice and an account
When I press "Send email"
Then it gets its number, its PDF is saved, the email goes out with the PDF attached, and the
invoice is sent with a note of who it was emailed to

### MAIL-06 A failed email leaves the invoice not sent · auto
Given the mail server refuses the email
When I press "Send email"
Then I see why, the invoice keeps its number and isn't marked sent, and Send tries again

### MAIL-07 A copy to myself · auto
Given my account says "Send me a copy"
When an invoice is emailed
Then the account's own address gets it as Bcc

### MAIL-08 Without an account I prepare the email myself · auto
Given no email account
When I send an invoice
Then "Prepare email" copies the message, shows the PDF and opens my mail app with To and
Subject, and "I sent it myself" marks it sent

### MAIL-09 Values are text, never markup · auto
Given a client named "<b>Acme</b> & Co"
When their invoice email is made
Then the message shows "<b>Acme</b> & Co" as written, and no header gets a second line

### MAIL-10 The logo and signature are in the email · auto
Given my company has a PNG logo and a signature image
When an invoice is emailed
Then the logo is at the top and the signature at the bottom, inside the email

### MAIL-15 A signature written my way · auto
Given my company's email signature, written in Markdown (bold, links, a line each)
When I put {{logo}} or {{signature_image}} on a line of it
Then that image shows there in the email, not at the top or the end; without them the logo is at
the top and the signature image under the text, as before; HTML in it shows as text

### MAIL-11 Changing the app's templates · auto
Given Settings → Email, its Templates
When I open the invoice email or a reminder, change its subject and message and save
Then the vault gets templates/email/<name>.md and the next email uses it; "Use the app's" takes
it away again; a subject with quotes or a line break still saves

### MAIL-12 How the email will look · auto
Given a template as I edit it
When I look at its preview
Then I see the subject and the email, logo and signature included, filled in from my latest
invoice (or from examples when there's none), and a warning for each placeholder that doesn't work

### MAIL-13 My own templates · auto
Given a name like "Weekly retainer"
When I add a template
Then templates/email/weekly-retainer.md starts as a copy of the invoice email; it can't be
deleted while a client or company uses it, and says which

### MAIL-16 One Email tab, accounts and templates · auto
Given Settings
When I open its Email tab
Then I see my sending accounts and my email templates, each in its own section; editing one fills
the tab and Back brings both again; unsaved changes are asked about before I leave; there is no
separate Email templates tab, and the palette's "Email templates" opens Email at its templates

### MAIL-17 A copy in my Sent folder · auto
Given an email account with "Save a copy to Sent" on
When the app sends an invoice, several together, a reminder or a test email through it
Then the same email is in the account's Sent folder, read; the folder is the one the server marks as
Sent, else "Sent", or the one I named; the server is the SMTP one with imap. for smtp., port 993

### MAIL-18 A copy that didn't save never undoes the send · auto
Given the copy can't be saved (wrong server, no such folder, a refused sign-in)
When an email goes
Then the invoice is sent and recorded, and I'm told the copy didn't save and why; the test email
says so too

### MAIL-19 Gmail keeps its own copy · auto
Given the Gmail preset
When I add the account
Then "Save a copy to Sent" stays off and says Gmail already saves one

### MAIL-20 I sign in with Google or Microsoft instead of a password · auto
Given Settings, Email, Add account, Google
When I choose "Sign in with Google" and allow the app in the browser
Then the account is filled in with my address and saved; no password is asked; only what lets the app
send is kept, in the keychain, never in a vault file; Microsoft works the same

### MAIL-21 Mail from a signed-in account goes through the provider · auto
Given an account signed in with Google or Microsoft
When the app sends an invoice, a reminder or a test email through it
Then it goes through the Gmail API or Microsoft Graph as the same email, Bcc included, and the
provider keeps it in Sent; "Save a copy to Sent" isn't offered for the account

### MAIL-22 A sign-in that stopped working says so · auto
Given Google or Microsoft no longer accepts the account's sign-in (revoked, or the password changed)
When an email goes through it
Then nothing is sent and I'm told to sign in again in Settings, Email; "Sign in again" there fixes it

### MAIL-23 My own client ID · auto
Given an account with its own client ID (and, for Google, its client secret)
When I sign in and send
Then they're used instead of the app's; the client secret is kept in the keychain; a build without
the app's own client ID says to add one

### REMIND-01 What a reminder says · auto
Given a sent invoice that isn't paid in full
When I press "Send a reminder" on it
Then the email comes from the template reminder-1 the first time and reminder-2 after that (mine
in templates/email/ win over the app's), says what is still owed ({{owed}}, after payments and
credit notes) and when it was due, and I can change every part. A draft, a paid invoice or a
credit note gets no reminder

### REMIND-02 Sending a reminder · auto
Given the reminder as I want it
When I send it (or prepare it in my mail app, or say I sent it myself)
Then it goes with the invoice's PDF, "reminded" is added to the invoice's history with its number
and who it went to, and nothing else about the invoice changes; the invoice shows how many went
