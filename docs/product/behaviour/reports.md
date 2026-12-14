# Reports

### REPORT-01 Income per month counts what was billed and what was received · auto
Given an invoice sent on 10 March for 1,000.00 EUR, paid 400.00 on 2 April and 600.00 on 5 May
When I open Reports, Income, for this year
Then March shows 1,000.00 billed, April 400.00 received, May 600.00 received

### REPORT-02 A credit note takes off in its own month · auto
Given an invoice of 1,000.00 EUR in March and a credit note of 200.00 against it in April
When I open Income for this year
Then March shows 1,000.00 billed and April shows minus 200.00

### REPORT-03 Each currency has its own total · auto
Given invoices in EUR and in RSD in the same month
When I open Income
Then the month has one row per currency, and nothing is converted

### REPORT-04 Income agrees with Overview · auto
Given any vault
When I open Income for this year
Then each month's billed and received equal Overview's

### REPORT-05 Unpaid invoices by how late they are · auto
Given unpaid invoices due 10 days ago, 45 days ago and in 5 days, and one paid in part
When I open Reports, Unpaid, today
Then the client's row shows each in its group, the part-paid one with only what is still owed

### REPORT-06 Tax per rate, by date of supply · auto
Given invoices supplied in the period with a 20 % code and a code with no tax, a credit note, and
an invoice supplied before the period
When I open Reports, Tax, for the period
Then each rate shows the codes that gave it, its number of invoices, its amount before tax and its
tax (the credit note taken off), the one with no tax too, and lines with no tax code as "No tax
code"; a rate shows its category ("0 % (E)") so two rates of 0 % differ; the earlier invoice
isn't counted

### REPORT-07 Filters narrow every report · auto
Given invoices for two companies and three clients
When I pick one company, one client and last quarter
Then Income and Tax count only those invoices, and Unpaid only that company's and client's
(what is owed counts whenever it was billed, so Unpaid has no period)

### REPORT-08 A report saves as CSV with the numbers on screen · auto
Given the Income report for this year
When I click Save as CSV
Then the file has the same rows and amounts as the screen
