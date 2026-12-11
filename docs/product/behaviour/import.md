# Import

Bringing past invoices in from a spreadsheet (a CSV), so their numbers continue and what they
were paid is known.

### IMP-01 Past invoices come in sent, numbered as they were · auto
Given a CSV with my invoices EX-01/26 and EX-02/26 for a client in my vault
When I import it
Then both are sent invoices with those numbers, dates, amounts and descriptions, their history
says they were imported from that file, and my next invoice for that client is EX-03/26

### IMP-02 Paid ones come in paid · auto
Given a row whose Paid column has a date, and one with a ✅
When I import them
Then both are paid; the first on that date, the second on its issue date with a note that the day
isn't known

### IMP-03 I see what will happen before anything changes · auto
Given a CSV
When I check it
Then I see each row with the number it will get or why it can't come in, and my vault is
unchanged

### IMP-04 A row that can't come in is skipped with the reason · auto
Given rows for a client not in my vault, with a date or amount that can't be read, or a number
already in my vault
When I import the file
Then those rows are skipped with the reason and the others come in

### IMP-05 A row without a number gets the next one · auto
Given a row with no invoice number, dated after the others of its client
When I import it
Then it gets the next number in that client's series

### IMP-06 A number that doesn't fit the series is refused · auto
Given my vault has EX-01/26 to EX-03/26 and a row numbered EX-07/26
When I import it
Then it is refused, saying it would be EX-04/26, and nothing is numbered

### IMP-07 An agent is told how to import, and checks without changing anything · auto
Given a spreadsheet or another app's export, and an agent connected to the app
When it reads the import guide and checks its CSV
Then it learns the columns and the steps (clients first, a mapping script, the check, totals
reconciled with the source, my go-ahead), and the check shows each row's number or problem and the
totals per currency that would come in, with nothing in my vault or its history changed

### IMP-08 An agent imports only where files may be edited, each step in the history · auto
Given a vault agents may prepare drafts in
When an agent adds a client and imports invoices
Then the client is added, the import is refused until I allow "Read, drafts and edit files", and
then the invoices come in; the vault's history has one entry per step, "Agent: Added client …",
"Agent: Imported 3 invoices from …"

### IMP-09 The same file imported again brings nothing in twice · auto
Given invoices imported from a file
When the same file is imported again
Then rows with numbers are in the vault already, and a row without one that matches an invoice
(same client, day, amount and currency) is skipped as "Looks like EX-03/26"; another amount comes in

### IMP-10 A comma without quotes is refused, not cut · auto
Given a row whose description has a comma but no quotes, like Support, April
When I check or import the file
Then that row is refused, saying a value with a comma needs quotes; empty values past the last
column are fine
