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


### PAY-17 A bank statement's payments are matched to invoices · auto
Given EX-02/26 owes 300.00 EUR and EX-03/26 owes 450.00 EUR, and a bank's CSV with a payment of
300,00 saying "Faktura EX 02 26", one of 450,00 from Example Tech with no number, and an outgoing
payment
When I import the statement
Then the first row pays EX-02/26 by its number, the second EX-03/26 by its amount, the outgoing
one isn't listed, and nothing is recorded yet

### PAY-18 The columns are found, or I choose them · auto
Given a statement whose columns are Datum, Potražuje, Svrha plaćanja and Nalogodavac, separated by
semicolons, with dates as 05.12.2026
When I import it
Then the date, amount, text and payer are found; for a file whose columns aren't found I choose
them, and the rows are read again

### PAY-19 I check and record the payments · auto
Given a statement matched as in PAY-17
When I change the second row to no invoice and record
Then EX-02/26 is Paid on the row's date with method bank and the row's text as its note, EX-03/26
is still owed, and each invoice's history says so

### PAY-20 The statement is kept as the proof · auto
Given payments recorded from Statement-Dec.csv
When I open EX-02/26
Then its payment names `payments/2026/Statement-Dec.csv` as its proof, a copy of the file in the
vault, which I can open

### PAY-21 A statement imported again records nothing twice · auto
Given payments recorded from a statement
When I import the same statement again
Then those rows say Already recorded on EX-02/26 and aren't recorded; a row paying more than is
owed records what is owed and says how much more arrived

### PAY-22 Money in another currency pays an invoice in full · auto
Given EX-04/26 owes 1,000.00 EUR, and an RSD account's statement with 117.250,00 saying EX-04/26
When I import and record it
Then EX-04/26 is Paid, its payment 1,000.00 EUR with 117,250.00 RSD received

### PAY-23 One payment that names several invoices pays them all · auto
Given EX-02/26 owes 300.00 EUR and EX-03/26 owes 450.00 EUR, and a statement row of 800,00 saying
"EX-02/26, EX-03/26"
When I import the statement
Then the row pays 300.00 EUR on EX-02/26 and 450.00 EUR on EX-03/26, found by their numbers, and
says 50.00 EUR more than owed arrived; recording records a payment on each, with the statement as
proof, and importing it again says it's already recorded on EX-02/26 and EX-03/26

### PAY-24 One payment of what a client owes on several invoices pays them · auto
Given Example Tech owes 300.00 EUR on EX-02/26 and 450.00 EUR on EX-03/26, and nobody else owes
750.00 EUR on one invoice or several
When a row of 750,00 from Example Tech with no number is imported
Then it pays both, found by its amount; when two sets of their invoices add up to it, it pays none

### PAY-25 I set a payment to pay more invoices · auto
Given a row paying EX-02/26
When I choose Also pays and pick EX-03/26
Then the row pays both, each up to what it owes, and Remove takes one off again; money in another
currency set to several invoices says it pays one invoice only
