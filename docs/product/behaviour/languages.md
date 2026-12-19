# Languages

What a client receives, the PDF and the email, is in the client's language, with their date and
number formats. The app's own screens stay as they are.

- **Language:** the client's `language`, else the vault's, else English.
- **Built in:** English and Serbian (Latin). `templates/pdf/labels/<language>.toml` adds any other
  language, or changes a built-in one's words. A word it leaves out falls back to the built-in
  language's word, else English.
- **Number format:** the client's `number_format`, else their own language's, else the vault's,
  else the vault language's. Serbian writes `1.234,56`, other languages `1,234.56`.
- **Settings → Languages** sets the vault's three defaults and each language's words, so neither
  needs a file edited by hand. Only the words typed in are written; a blank one keeps the built-in
  word, which the form shows. The built-in templates print some words in capitals, and say which.
- **A sent invoice** keeps the language and formats it was sent in.
- **Emails:** `templates/email/<name>.<language>.md` comes first, then `<name>.md`, then the built-in
  one in the language, else in English.

### LANG-01 A Serbian client's PDF is in Serbian · auto
Given Example Tech has language `sr` and an invoice of 3,700.00 EUR
When I look at its PDF
Then it says FAKTURA, Broj fakture, Datum izdavanja and UKUPNO, and the total is 3.700,00, even
though the vault writes 1,234.56

### LANG-02 A number format of the client's own · auto
Given Example Tech has `number_format = "1 234,56"` and language `en`
When I look at an invoice with a line of 2.5 days at 580.00
Then the PDF prints 2,5 and 580,00, and its words stay English; once sent, it keeps them when the
client's language or format changes

### LANG-03 A labels file adds a language · auto
Given Example Tech has language `de`, and `templates/pdf/labels/de.toml` says `invoice = "RECHNUNG"`
and `total = "GESAMT"`
When I look at its invoice's PDF
Then it says RECHNUNG and GESAMT, and the words the file leaves out are English

### LANG-04 Quotes, credit notes and statements follow the language too · auto
Given Example Tech has language `sr`
When I look at a quote's, a credit note's and a statement's PDF
Then they say PONUDA and Važi do, KNJIŽNO ODOBRENJE, and IZVOD OTVORENIH STAVKI

### LANG-05 The email is in the client's language · auto
Given Example Tech has language `sr`, and the vault has no `templates/email/default.md`
When I write the email for its invoice
Then the subject and text are the built-in Serbian ones, with the amount as 3.700,00 EUR; with
`templates/email/default.sr.md` in the vault that file is used instead

### LANG-06 One email for several invoices uses the client's dates · auto
Given Example Tech has `date_format = "D. MMMM YYYY."` and language `sr`, and two invoices for
November and December 2026
When I write one email for both
Then its period reads 1. novembar 2026. – 31. decembar 2026.

### LANG-07 The client form sets the language and formats · auto
Given I edit Example Tech
When I choose Serbian, the date format `DD.MM.YYYY.` and the number format `1.234,56`
Then the form shows how a date and an amount will print, and the client's file keeps the three

### LANG-08 Settings sets the vault's defaults · auto
Given the vault has language `en`, date format `DD/MM/YYYY` and number format `1,234.56`
When I open Settings → Languages and set `MM/DD/YYYY` and `1.234,56`
Then it shows how a date and an amount will print, and `vault.toml` keeps the three, its comments
and every other key

### LANG-09 Settings changes a language's words · auto
Given English has no labels file
When I open English in Settings → Languages, type "Bill to" for To and save
Then `templates/pdf/labels/en.toml` says `to = "Bill to"` and nothing else, the PDF prints it, and
a blank word shows the built-in one; Built-in words moves the file to the vault's trash

### LANG-10 Settings adds a language · auto
Given the vault has no German words
When I add the language `de`, type RECHNUNG for Invoice and save
Then `templates/pdf/labels/de.toml` says `invoice = "RECHNUNG"`, and German is in the client form's
language list; a code like `Deutsch!` is refused with the reason
