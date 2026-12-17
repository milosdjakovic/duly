# Payments

Marking invoices paid and seeing what is owed (F012).

### PAY-01 I mark a sent invoice paid · auto
Given a sent invoice of 300.00 EUR
When I mark it paid on 25/09/2026
Then it shows Paid, the payment is in its file with that date and amount, and its history says so

### PAY-02 A part payment leaves the rest owed · auto
Given a sent invoice of 300.00 EUR
When I record 100.00 EUR paid
Then it shows Partially paid with 200.00 EUR outstanding; recording 200.00 EUR more makes it Paid

### PAY-03 Overdue is worked out, never stored · auto
Given a sent invoice due 30/09/2026 and not paid
When I look on 01/10/2026
Then it shows Overdue; once paid it shows Paid whatever the date

### PAY-04 Only what is owed can be paid · auto
Given a draft, a numbered invoice not yet sent, or a sent one with 100.00 EUR owed
When I try to record a payment, or 150.00 EUR on the last one
Then it is refused with the reason, and nothing changes

### PAY-05 I take back a payment I recorded by mistake · auto
Given a paid invoice
When I remove its payment
Then it shows Sent (or Overdue) again, and its history keeps what was removed

### PAY-06 Paying doesn't unlock anything · auto
Given a paid invoice
Then its lines, dates and parties can't be changed, and its PDF is the one that was sent

### PAY-07 I cancel an invoice sent by mistake · auto
Given a sent invoice with no payments
When I cancel it, saying why
Then it shows as Cancelled, keeps its number and file, isn't owed or late, doesn't count in the
year's totals, and its history says when and why

### PAY-08 Only an invoice with nothing paid can be cancelled or unlocked · auto
Given a sent invoice with a payment on it
When I try to cancel or unlock it
Then I'm told to take back the payment first, or to correct it with a credit note; and while a
sent credit note corrects it, I'm told to cancel the credit note first

### PAY-09 I unlock a sent invoice to fix it, and the reason is kept · auto
Given a sent invoice with no payments
When I unlock it, saying why
Then it's Not sent again: its lines, dates and notes can be fixed (not its number, client or
company), its history says when and why, and Send marks it sent again with the same number

### PAY-10 I make a credit note from a sent invoice · auto
Given a sent invoice XT-12/2026 (paid or not)
When I choose Make a credit note
Then a draft credit note opens for the same client, company, currency and period, with the
invoice's lines to change, saying it corrects XT-12/2026; it's numbered like the client's invoices
when sent. It isn't sent for more than is left to correct, for another client or currency, or
once XT-12/2026 is cancelled or unlocked

### PAY-11 A sent credit note lowers what's owed and billed · auto
Given XT-12/2026 for 1,000.00, nothing paid, and a sent credit note for 300.00 correcting it
When I look at the invoice, the list or Overview
Then XT-12/2026 has 700.00 owed, the credit note itself is owed nothing and can't be paid, and
this year's billed is 700.00 for the two. Paying the 700.00 (or a credit note for all of it)
makes it Paid; cancelling or unlocking the credit note makes it owed again

### PAY-12 A credit note's PDF says what it is · auto
Given a credit note correcting XT-12/2026
When its PDF is made
Then it's titled Credit note, names XT-12/2026 as the invoice it corrects, and has no due date

### PAY-13 A client's statement lists what they still owe · auto
Given a client with an invoice late, one paid in part, one paid, a draft and a credit note
When I make their statement on 8 December
Then the PDF lists the late and the part-paid invoices, the earliest due first, each with its
issue and due date, total, what is still owed and how many days late; then what is owed in all and
of that what is late; not the paid one, the draft or the credit note

### PAY-14 A statement is from one company · auto
Given a client with open invoices from two of my companies
When I ask which statements there are
Then there is one per company, each listing only that company's invoices with its details

### PAY-15 My own statement template is used when the vault has one · auto
Given `templates/pdf/statement.typ` in the vault
When I make a statement
Then the PDF is made from it, not from the app's

### PAY-16 Statement PDF from a client's menu · auto
Given a client with open invoices
When I choose Statement PDF in the client's menu and pick a folder
Then the statement is saved there and the app says where; a client with nothing open says so
instead of an empty PDF

