# Placeholders

`{{…}}` in invoice number patterns, file paths, email text and line descriptions.

### PH-01 Placeholders fill in from my records · auto
Given a client "Example Ltd" billed from my company "Acme Studio"
When text says "Invoice for {{client.name}} from {{identity.name}}"
Then it reads "Invoice for Example Ltd from Acme Studio"

### PH-02 A missing value leaves a gap and a warning, never an error · auto
Given a client with no custom field "po_number"
When text says "PO {{client.custom.po_number}}"
Then it reads "PO " and the preview warns that `client.custom.po_number` has no value

### PH-03 Dates in the client's format and language · auto
Given a client with date format "D. MMMM YYYY" and language "sr"
When text says "{{period.start}}" for a period starting 1 September 2026
Then it reads "1. septembar 2026"; without their own format, the vault's format is used

### PH-04 My own fields are placeholders too · auto
Given my company has a custom field "VAT office" with the value "Novi Sad"
When text says "{{identity.custom.vat_office}}"
Then it reads "Novi Sad"

### PH-05 A file path can't leave its folder · auto
Given a client named "A/B Studio"
When the PDF path is "{{vault}}/output/{{client.name}}.pdf"
Then the file is "output/A-B Studio.pdf" inside the vault, not in a folder "A"

### PH-06 Formats and fallbacks · auto
Given an invoice with sequence 7
When text says "{{seq | pad:3}} {{client.custom.ref | default:\"none\"}} {{client.name | upper}}"
Then it reads "007 none EXAMPLE LTD" with no warning

### PH-07 Invoice number parts · auto
Given a client with prefix "AP", sequence 1 and an issue date in 2027
When the number pattern is "{{prefix}}-{{seq | pad:2}}/{{yy}}"
Then it reads "AP-01/27"

### PH-08 The picker's list · auto
Given my vault, with a client whose custom field is "PO number"
When a field offers placeholders
Then the list has every built-in one with an example ({{invoice.number}}: EX-37/26), then
{{client.custom.po_number}} with the client's value; {{vault}} only in file paths

### PH-09 Placeholder at the label · auto
Given a field that takes placeholders
When I press "Placeholder" at its label and pick one, after searching or scrolling
Then `{{key}}` goes in where the cursor was, and the cursor is after it

### PH-10 "/" in the field · auto
Given a field that takes placeholders
When I type "/" and then a few letters
Then a list opens at the "/", under its line like an editor's autocomplete, and narrows as I type; Enter or a click puts `{{key}}` in
place of "/" and the letters; Space, Esc, or letters nothing matches close it and leave what I
typed, so "07/09" and "invoices/2026" stay as typed; Esc doesn't close a dialog the field is in
