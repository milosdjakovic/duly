# Reports

### REPORT-01 Income per month counts what was billed and what was received · planned
Given an invoice sent on 10 March for 1,000.00 EUR, paid 400.00 on 2 April and 600.00 on 5 May
When I open Reports, Income, for this year
Then March shows 1,000.00 billed, April 400.00 received, May 600.00 received

### REPORT-02 A credit note takes off in its own month · planned
Given an invoice of 1,000.00 EUR in March and a credit note of 200.00 against it in April
When I open Income for this year
Then March shows 1,000.00 billed and April shows minus 200.00

### REPORT-03 Each currency has its own total · planned
Given invoices in EUR and in RSD in the same month
When I open Income
Then the month has one row per currency, and nothing is converted

### REPORT-04 Income agrees with Overview · planned
Given any vault
When I open Income for this year
Then each month's billed and received equal Overview's

### REPORT-05 Unpaid invoices by how late they are · planned
Given unpaid invoices due 10 days ago, 45 days ago and in 5 days, and one paid in part
When I open Reports, Unpaid, today
Then the client's row shows each in its group, the part-paid one with only what is still owed

### REPORT-06 Tax per code, by date of supply · planned
Given invoices supplied in the period with a 20 % code, a 10 % code and an exempt code
When I open Reports, Tax, for the period
Then each code shows its number of invoices, its amount before tax and its tax, the exempt one
with no tax

### REPORT-07 Filters narrow every report · planned
Given invoices for two companies and three clients
When I pick one company, one client and last quarter
Then Income, Unpaid and Tax count only those invoices

### REPORT-08 A report saves as CSV with the numbers on screen · planned
Given the Income report for this year
When I click Save as CSV
Then the file has the same rows and amounts as the screen
