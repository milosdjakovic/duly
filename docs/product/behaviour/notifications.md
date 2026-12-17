# Notifications, menu bar and opening at login

All three are per computer, off until turned on, and only ever tell: nothing is sent, billed or
reminded by itself (decision 0031).

### NOTIFY-01 The day's summary says what is due · auto
Given two invoices late, one due in 5 days, one due in 12 days, a schedule with 3 periods to bill
and a draft
When the day's summary is made
Then it says "2 invoices late, 1 due this week, 3 periods to bill, 1 draft to send"

### NOTIFY-02 Nothing due, no notification · auto
Given no late invoices, none due within a week, nothing to bill and no drafts
When the day's summary is made
Then there is none, and no notification shows

### NOTIFY-03 Once a day, from 9:00 · auto
Given daily notifications are on
When the app checks at 8:30, at 9:10, again at 15:00, and the next day at 9:05
Then it notifies at 9:10 and the next day at 9:05, and not at 8:30 or 15:00

### NOTIFY-04 The switches are this computer's, off at first · auto
Given a new install
When I open Settings, This computer
Then the menu bar icon, opening at login and daily notifications are all off; turning one on keeps
it on after a restart, and the vault doesn't change

### NOTIFY-05 The menu bar icon keeps the app running · manual
Given the menu bar icon is on
When I close the window
Then the app keeps running in the menu bar, its menu says what is due, and its Open item shows the
window again
