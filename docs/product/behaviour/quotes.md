# Quotes

A quote is the invoice's lines sent before the work, and turned into an invoice draft once the
client agrees. It is never money owed: nothing counts it but the Quotes list.

### QUOTE-01 A quote isn't money owed · auto
Given a sent quote for Example Tech of 1,500.00 EUR
When I look at the dashboard, reports, VAT limits, invoices and Example Tech's statement
Then the quote is in none of them, and the next invoice number is the same as without it

### QUOTE-02 Sending numbers a quote in its own series · auto
Given ACME Studio has sent no quotes in 2026 and has invoices up to AC-14/2026
When I send a quote for Example Tech on 10 December 2026, and then another
Then they are Q-01/2026 and Q-02/2026, marked sent and locked; a company whose numbering has
`quote_pattern = "QT-{{seq}}"` gets QT-1

### QUOTE-03 A quote's PDF · auto
Given a quote valid until 9 January 2027
When I look at its PDF
Then it is titled QUOTE, says Quote no. and Valid until 09/01/2027, and has no bank details

### QUOTE-04 A quote is valid for 30 days to start with · auto
Given a new quote issued on 10 December 2026
When I open it
Then Valid until is 9 January 2027, and I can change it before it is sent

### QUOTE-05 Accepted, declined, expired · auto
Given a sent quote valid until 1 December 2026, and it is 10 December
When I look at the list
Then it shows Expired; when I mark it Accepted it shows Accepted, and a declined one shows Declined

### QUOTE-06 Make invoice from a quote · auto
Given a sent quote for Example Tech with two lines, a note and a block added
When I press Make invoice
Then an invoice draft for Example Tech opens with the same company, currency, lines, note and
block; the quote shows Invoiced, its history names the draft, and the draft remembers the quote

### QUOTE-07 The quote email · auto
Given a quote for Example Tech
When I send it
Then the email is the built-in quote email, or `templates/email/quote.md` from the vault when it is
there, with the quote's PDF attached

### QUOTE-08 Only a draft quote is deleted · auto
Given a draft quote and a sent one
When I delete each
Then the draft goes; the sent one stays and the app says it can only be declined
