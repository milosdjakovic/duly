# Changelog

What changed in each release of Duly.

## 0.5.0, 2026-12-21

### Added

- Email accounts can sign in with Google or Microsoft instead of a password: Settings → Email, Add account, "Google, signed in" or "Microsoft, signed in". Duly may only send email, never read it; mail goes through the Gmail API or Microsoft Graph, which keep it in Sent. An account can use its own client ID. The vault format moves to version 9.

## 0.4.0, 2026-12-21

### Added

- Invoices → Bank statement reads the CSV your bank exports, matches each payment in to the invoice it pays (by its number, else its amount; money in another currency pays an invoice in full), and records them all once you've checked them. The statement is kept in the vault, payments/<year>/, and each payment opens it as its proof.
- Bank statement import pays several invoices from one payment: a payment naming several invoice numbers pays them all in turn, one matching what a client owes on a set of invoices pays that set, and any payment can be set to also pay another invoice. Each invoice gets its own payment, and importing the statement again records nothing twice.

## 0.3.0, 2026-12-20

### Added

- A client's language now gives what they receive: the PDF's words (English and Serbian built in, any other from templates/pdf/labels/<language>.toml), amounts in their number format (1.234,56), and the built-in emails in Serbian (templates/email/<name>.<language>.md for your own). The client form has Language, Date format and Number format, each showing how it prints. A sent invoice keeps the language and formats it was sent in. The vault format moves to version 8.
- An email account can save a copy of every email the app sends to its Sent folder (IMAP), off by default. A copy that fails never undoes the send: the screen says why. The vault format moves to version 6.
- A company can print its invoice PDFs on US Letter instead of A4, in its PDF section. A sent invoice keeps the paper it was sent on. The vault format moves to version 5.
- A Serbian company has an "In the VAT system" switch in its Tax section that sets its tax codes, with the note explaining no VAT editable beside it. The Serbian preset notes are in English only and cite Article 12(4).
- Settings → Languages sets the language, date format and number format every client gets by default, and changes any word a PDF prints, in English, Serbian or a language you add.
- Settings, This computer: a menu bar icon that says what is due, opening at login, and a notification once a day of invoices late or due this week, periods to bill and drafts to send. Each is off until turned on, and nothing is ever sent by itself.
- Quotes, a section after Invoices: a quote has an invoice's lines, valid until a day (30 days to start with), its own numbers (Q-01/2026), PDF and email. Mark it accepted or declined, and Make invoice turns it into an invoice draft. A quote is never counted as owed. Quotes takes ⌘3, so Schedules to Reports move one shortcut on. The vault format moves to version 7.
- A client statement PDF, from a client's menu on Clients: every sent invoice they still owe on, with due dates, days late and the total, from one of your companies. templates/pdf/statement.typ in the vault replaces its template.

### Changed

- Settings has one Email tab with two sections, Accounts and Templates, in place of the separate Email and Email templates tabs.
- In the VAT system, the note for clients abroad starts empty for you to word, and a code outside the scope of VAT no longer warns when it has no note.

### Fixed

- The highlighted item in a dropdown (select, menu, combobox, command palette) now stands out from the glass in light and dark.
