# Invoicing behaviour

### INV-01 The VAT note follows the tax on the lines · planned (F007)
Given a tax code "No Serbian VAT: services abroad" that applies to clients outside Serbia
When I create an invoice for a client in Germany
Then its lines use that code, the invoice prints the code's note once, and I can change the code per line

### INV-06 A note that contradicts the tax is flagged · auto
Given an invoice line with Serbian VAT at 20 %
When the invoice also uses a code whose note says VAT is not charged
Then the editor warns before sending, and nothing is changed for me

### INV-02 A client can opt out of an automatic block · auto
Given an automatic EU block and a client in the EU that excludes it
When I create an invoice for that client
Then the block is not on the invoice

### INV-03 Editing a block doesn't change existing invoices · auto
Given an issued invoice that already has a block's text
When I change the block's wording
Then the existing invoice keeps the old wording; new invoices get the new one

### INV-04 My own block for anything the app has no field for · auto
Given I create a block "Purpose code" with a field `280`, placed under the payment details
When I add it to a client
Then every new invoice for that client prints "Purpose code: 280" in the payment section

### INV-05 Old note groups become blocks · auto
Given a vault from format 1 with a note for the "eu" country group
When the app opens it
Then there is an automatic block with that note for the "eu" group, a client whose own note
replaced the group's leaves the block out, and nothing else changed

### INV-07 A block I add to a client is chosen for their invoices · auto
Given a block "Purpose code" that isn't automatic
When I add it to a client
Then their new invoices get it, after the automatic blocks placed before it; a block the client
lists that no longer exists is reported, not silently dropped

### INV-08 Country groups are mine to name and fill · auto
Given Settings → Country groups
When I add a group "balkans" with RS and BA, or the "EU member states" preset
Then block rules can use it; I can't delete a group while a block's rules name it

### INV-09 Block presets are starting points I own · auto
Given the presets "Payment reference", "Payment purpose code" and "Thank you"
When I add one
Then it's a copy in my vault that I edit like any block; it isn't automatic until I make it so

### INV-10 A one-off invoice with a week and a piece of work · auto
Given a client "Example Ltd" in EUR
When I add a line "Software development" for 7–11 Sep at 300.00 and a line "Website redesign" for 1,200.00
Then the draft shows both lines, the tax and a total of 1,500.00 EUR, and it reads back the same after saving

### INV-11 A line from a service is a starting point · auto
Given a service "Software development" at 300.00 per week, which Example Ltd gets for 250.00
When I add it to their invoice for the week of 7 Sep
Then the line has the service's text with that week's dates, 250.00, and its tax, and I can change any of it

### INV-12 Drafts follow my records; sending freezes them · auto
Given a draft for Example Ltd
When I fix their address and open the draft again
Then it shows the new address; once sent, a later change to their address no longer reaches it

### INV-13 Sending gives the next number in the client's series · auto
Given my company counts per client as EX-01/26 and Example Ltd (EX) already has EX-01/26
When I send a new invoice for them, and one for Other Co (OC)
Then they become EX-02/26 and OC-01/26 (Other Co's first number asks where the series starts,
01 by default); drafts never take a number

### INV-14 A series I started before the app continues · auto
Given no 2026 invoice for Example Tech (XT) in the vault, and my last one outside the app was XT-36/2026
When I send their first invoice of 2026 from the app
Then the app asks where the series continues and how it reads; I enter 37 and "XT-37/2026", and
their next invoice this year is XT-38/2026

### INV-15 December's work invoiced in January · auto
Given work done in December 2026
When I send its invoice on 10 January 2027
Then it is EX-01/27, dated 10 January, with "date of supply 31.12.2026"

### INV-16 The due date follows the terms · auto
Given Example Ltd pays in 21 days, my company in 14, the vault in 30
When I send an invoice for Example Ltd on 1 Oct, and one for a client without terms
Then they are due 22 Oct and 15 Oct; I can change either before sending

### INV-17 The bank account follows the currency · auto
Given my company has a EUR account and a USD account
When I make an invoice in USD
Then the payment details are the USD account's

### INV-18 Sending numbers and locks the invoice · auto
Given a draft with a typo
When I fix it, save, and send it (for now: I send it myself, the app records it)
Then the fix is kept, the invoice has its number and is marked sent, and it can't be edited
(corrections: F012)

### INV-19 No series, no number · auto
Given my company counts per client and Other Co has no prefix
When I try to send their invoice
Then nothing is numbered, and I'm asked to give Other Co a prefix first

### INV-20 A numbered invoice not marked sent · auto
Given an invoice that has its number but isn't marked sent (from an earlier version, an import or
a hand edit)
When I open it
Then it shows as "Not sent", still editable, and Send marks it sent with the number it has

### INV-21 An invoice opens short: client, description and amount, total · auto
Given a draft whose lines have no quantity (or 1) and automatic tax (a unit like "week" may be set)
When I open it
Then each line shows its description and amount; typing an amount changes the line's amount (or
its rate, when the quantity is 1); dates, currency, layout, blocks and notes are under More, whose
label says what's set there, and opening More is remembered

### INV-22 A line with more opens whole · auto
Given a line with 8 hours at 50.00, or its own tax
When I open the invoice
Then that line shows its quantity, unit, rate and tax; any line opens or closes with
"Quantity, rate and tax"

### SCHED-01 Catch-up invoices are issued today with each week as the date of supply · auto
Given a weekly schedule and three unbilled weeks
When I generate them today
Then each draft has its week as the service period (Monday to Friday) and supply date, and no
issue date of its own, so sending it today dates it today

### SCHED-02 Backdating stays possible, with a warning when numbers go out of date order · planned (F013)
Given my schedule's issue-date rule is "period end" and invoice #40 is dated today
When catch-up would create #41 dated last month
Then the review screen warns before numbering, and I can keep the dates, use today, or cancel

### SCHED-03 Backdated invoices aren't overdue on arrival · planned (F013)
Given the rule "period end" and terms "net 21" counted from the generation day
When I generate an invoice for a period that ended a month ago
Then its due date is 21 days after today

### SCHED-04 A schedule shows the weeks not billed yet · auto
Given a weekly schedule last billed up to Friday 4 September, and today is 30 September
When I open Schedules
Then it says "3 weeks to bill": the weeks starting 7, 14 and 21 September (the week under way
counts only if the schedule bills at the start of a period)

### SCHED-05 Several weeks in one invoice · auto
Given a schedule that combines periods
When I bill two weeks at once
Then one draft is made with a line for each week, and its period spans both

### SCHED-06 A range I choose, billed by hand · auto
Given a weekly schedule
When I bill the range 1 to 30 June
Then every week starting in it gets a draft, and the schedule's last billed day doesn't move back

### SCHED-07 An invoice I only make now and then · auto
Given a schedule set to "Only when I make one"
When I choose "Make one now"
Then a draft with its lines is made, without a period, and nothing is ever "to bill"

### SCHED-08 I choose which weeks to bill · auto
Given a schedule with 3 weeks to bill
When I choose "Bill 3 weeks", untick the middle week and make the drafts
Then drafts are made for the other two, and the app says where they are

### SCHED-09 Drafts show their week in the list · auto
Given three drafts a schedule made, none sent yet (so none has a date)
When I look at Invoices
Then each shows its period, like "16 Nov to 20 Nov 2026", and they're listed in the order of
their weeks

### SCHED-10 Several drafts in one email · auto
Given three drafts for one client, for three weeks
When I choose "Send drafts", keep "One email with all of them" and send
Then the email (filled in for all of them, and mine to change) goes once with the three PDFs,
the numbers follow the weeks, all three are marked sent, and the dialog says how each went

### SCHED-11 Several drafts, one email each · auto
Given drafts I choose to send one email each (always so when they're for different clients)
When I send them
Then each goes with its own email from its template, in the order of their periods; one that
can't go says why and the others still go

### SCHED-12 A quantity asked when billing · auto
Given a schedule line set to "Ask when billing" (`quantity = "ask"`)
When I bill periods, or make the next one now
Then each period has a field for that line's quantity, and its draft gets that quantity and
amount; a field left empty gives the line no quantity and 0, to fill in on the draft

### INV-23 Narrowing the invoice list · auto
Given the Invoices list
When I pick a client, a company, a status (Outstanding, Overdue, Paid, Draft, Cancelled), issue dates
from and to, or amounts from and to in the row above it
Then only the invoices matching all of them show, and Clear filters shows them all again;
the list has no search box (finding one by name is the command palette's job)
