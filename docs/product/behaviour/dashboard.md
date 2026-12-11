# Dashboard

### DASH-01 Who owes what, what's late, and the year in numbers · auto
Given an invoice sent in September and not paid (due 5 October), one sent today and paid in part,
one sent today and paid, a draft, and a weekly schedule three weeks behind
When I open the dashboard on 8 December
Then it shows the schedule to bill, the draft to send, the September invoice 64 days overdue, what
the client owes in all and of that what's late, and this year's billed, received, open and late
amounts with billed and received per month

### DASH-02 Last year's invoices are still owed but don't count in this year · auto
Given an invoice sent and paid in part in December
When I open the dashboard in January
Then what's still owed shows, while this year's billed and received are nothing yet

### DASH-03 The overview is the first screen · auto
Given a vault with sent, late and part-paid invoices, a draft and a schedule behind
When I open the app
Then Overview shows what I'm owed, of that what's late, and this year's billed and received; then
the weeks to bill (with a button to bill them) and the drafts to send (with Send drafts); the late
invoices with days overdue; what is outstanding per client; and invoiced and received month by month, also as a
table

### DASH-04 A vault with no invoices says what the overview will show · auto
Given a vault with no invoices and no schedules
When I open Overview
Then it says what will show here once I send invoices, with a way to Invoices

### DASH-05 Due soon · auto
Given unpaid invoices due in 3 days, in 8 days and in 21 days, and a paid one due in 3 days
When I open Overview
Then Due soon lists the one due in 3 days, then the one due in 8 days
