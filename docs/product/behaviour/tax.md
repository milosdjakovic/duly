# Tax behaviour: tax codes, which one a line gets, the registration threshold

Tax codes are in `tax.toml` (format and the chain: `docs/vault-format/tax.md`, decision 0020).

### TAX-01 No tax codes yet: presets for my country · auto
Given a vault without `tax.toml` and a default company in Serbia
When I open Settings → Tax
Then I see the presets for Serbia and for any country, each with its category, rate and note,
and nothing is written until I add one

### TAX-02 Adding a preset copies it · auto
Given the preset "Not in the VAT system"
When I add it
Then `tax.toml` has a copy of it (and becomes the default if it's the first code), and the code
says "confirm the wording with your accountant" until I fill in who confirmed it

### TAX-03 Editing a code · auto
Given a code
When I change its label, category, rate, note, reason code, "counts toward the VAT threshold" or
when it applies, and save
Then `tax.toml` has the change, with comments and keys I typed by hand kept

### TAX-04 Warnings, never silent fixes · auto
Given a code with category S and rate 0 %, or category O with a rate, or no note and no reason
code for a 0 % code
Then the code shows a warning saying what doesn't fit, and saving still works

### TAX-05 A code's id never changes · auto
Given a new code "Serbian VAT 20 %"
When I save it
Then it gets an id from its label, unique in the file; renaming the label later keeps the id

### TAX-06 A code in use can't be deleted · auto
Given a code named by a service, a client, a company, a schedule or the default
When I delete it
Then nothing changes and I see who uses it; an unused code is removed

### TAX-07 Which code a line gets · auto
Given codes, a company and a client
Then a line's code is the first one set of: the service's, the client's, the company's, the first
code whose "when" matches the client's country and the company, the default; a code named that
isn't in the file is skipped

### TAX-08 A company's tax and VAT threshold · auto
Given my company isn't VAT-registered
When I set its tax to "Not in the VAT system" and turn on the VAT threshold (8,000,000 RSD, any
12 months in a row)
Then `identity.toml` has `tax` and `[tax_threshold]`, and every invoice from it gets that code

### TAX-09 A client's and a service's own code · auto
Given a client or a service
When I pick a tax code for it, or leave it on automatic
Then its file has `tax = "<id>"`, or no `tax` key for automatic

### TAX-10 Setting up tax from the company · auto
Given my company and its country
When I open its Tax section
Then I see which code clients in its country, in each country a rule names, and everywhere else
get; with no codes yet, its country's presets to add right there; and a way to all tax codes

### TAX-11 A company's tax for clients at home and abroad · auto
Given my company in Serbia with "Not in the VAT system" for clients in Serbia and "Services
abroad" for clients abroad
When I make invoices for a Serbian client, a UK client and a client with no country
Then the Serbian client's and the client with no country's lines get "Not in the VAT system", the
UK client's get "Services abroad"; with no abroad code, every client gets the home one

### TAX-12 One code for a whole invoice · auto
Given a draft whose lines get their tax automatically
When I pick a code for the invoice under More
Then every line gets it, except a line with its own code

### TAX-13 The VAT threshold on Overview · auto
Given my company watches 8,000,000 RSD over 12 months, with sent RSD invoices whose code counts,
invoices whose code doesn't, and an invoice in EUR whose code counts
When I open Overview
Then I see the counted total against 8,000,000 RSD and its share, what isn't counted (codes that
don't count, and the EUR invoice, not converted), and a warning from 80 % and when over

### TAX-15 A limit from before keeps counting what it did · auto
Given a company file from format 3 with one `[tax_threshold]`
When the app reads it
Then it is the first of the company's limits, counting invoices supplied in its window as before

### TAX-16 A limit counted by payments received · auto
Given my company in Serbia watches 8,000,000 RSD, payments received over the last 12 months
When invoices are paid in RSD, or in EUR with what arrived in RSD typed with the payment (then or
later, from the payment's row)
Then Overview adds each payment in the window, whatever the invoice's date, by the share of the
invoice whose codes count; RSD that arrived for an EUR payment counts; an EUR payment without it
is listed with its invoice to open, not added; credit notes don't change what arrived

### TAX-17 Several limits, last year and this year · auto
Given a company with two limits, 25,000 EUR last calendar year and 100,000 EUR this year
When I open Overview
Then each has its own bar, named, with its own days and what it counts

### TAX-18 Limits preset by country · auto
Given a company in Serbia, the UK, Germany or Croatia
When I open its Tax section
Then "Use the limit for <country>" (or "limits") fills in what is published there, as a starting
point to check with an accountant: Serbia 8,000,000 RSD over the last 12 months by payments
received; the UK 90,000 GBP over the last 12 months; Germany 25,000 EUR last year and 100,000 EUR
this year; Croatia 60,000 EUR last year and this year

### TAX-19 Watching a VAT limit is optional · auto
Given a company, even in a country with a preset
When I open its Tax section
Then it watches no VAT limit until I add one or use the country's; with none, a note says
Overview shows no VAT threshold for it; removing every limit brings the note back

### TAX-14 A US company's presets · auto
Given a company in the US with no tax codes
When I open its Tax section
Then I can add "No sales tax" for clients in the US and "Outside US tax: client abroad" for clients
abroad

### TAX-20 Is my company in the VAT system · auto
Given a company in Serbia
When I turn "In the VAT system" on
Then clients in Serbia get Serbian VAT 20 % and clients abroad get no VAT with its reason, the codes
added to tax.toml if missing; turned off, every client gets "not in the VAT system"; a sent invoice
keeps the tax it was sent with, a draft follows

### TAX-21 The reason for no VAT, edited on the company · auto
Given the switch, off or on
When I change the note under it and save the company
Then that code's note in tax.toml is what I typed, and the next invoices print it; an empty note
prints nothing

### TAX-22 Serbian presets in English · auto
Given the Serbian presets
When I add "Not in the VAT system" or "services to a foreign client"
Then "Not in the VAT system" says "Not registered for VAT.", in English only; "services to a foreign
client" has no note: in the VAT system, I write the reason my accountant gives, or leave it empty

