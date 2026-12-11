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
