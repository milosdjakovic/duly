# Companies behaviour: the businesses I invoice from

In the vault a company is an *identity*: `identities/<folder>/identity.toml`, with its logo and
signature next to it (format: `docs/vault-format/identity.md`).

### COMP-01 No companies yet · auto
Given a vault without companies
When I open Companies
Then I see "No companies yet." and an "New company" button, and the ? button at the top right says what a company is

### COMP-02 Adding a company needs only a name · auto
Given I clicked "New company"
When I type the name "Acme Studio" and save
Then `identities/acme-studio/identity.toml` exists with that name and nothing else I didn't fill in,
and the company is in the list

### COMP-03 Cancelling an add leaves nothing behind · auto
Given I clicked "New company" and typed a name
When I leave without saving and confirm discarding
Then no folder or file was created

### COMP-04 Two companies with the same name · auto
Given a company "Acme Studio"
When I add another company with the same name
Then it gets its own folder `acme-studio-2`, and the first one is unchanged

### COMP-05 Renaming keeps the folder · auto
Given the company "Acme Studio" in the folder `acme-studio`
When I rename it to "Acme Design" and save
Then the name changes in the file and the folder is still `acme-studio`

### COMP-06 The first company becomes the default · auto
Given a vault without companies
When I add my first company
Then `vault.toml` names it as the default company, and its card shows "Default"

### COMP-07 Choosing another default · auto
Given two companies, the first one the default
When I open the second (its card's cog) and choose "Make default"
Then `vault.toml` names the second, and only its card shows the "Default" tag (along the bottom,
where clients' tags are)

### COMP-08 Unsaved changes are never lost by accident · auto
Given I changed a company's email and didn't save
When I look at the form, then try to go to another section
Then a dot shows unsaved changes, and the app asks Save, Don't save or Cancel; ⌘S saves at any time

### COMP-09 ID labels are suggested for my country · auto
Given a company in Serbia
When I add an ID field
Then "Matični broj (company no.)" and "PIB (tax ID)" are suggested, and I can type any other label

### COMP-10 A logo is copied into the vault · auto
Given a company without a logo
When I choose a PNG, JPG or SVG from anywhere on my computer
Then the image is copied into the company's folder and the file names it; the original stays where it was

### COMP-11 Replacing or removing the logo keeps the old one in the trash · auto
Given a company with a logo
When I choose another image, or remove the logo, and save
Then the old image is in the vault's trash, not deleted

### COMP-12 Signature as image, text or both · auto
Given a company
When I add a signature image, a text signature, or both, and save
Then the file has exactly what I added

### COMP-13 Bank accounts by currency · auto
Given a company
When I add an account from "IBAN / SWIFT" or "USD wire" and tick its currencies
Then the account is saved with the template's fields and my values, in the order I see

### COMP-14 The first account for a currency is its default · auto
Given two accounts that both take EUR
When I move the second one above the first and save
Then it is listed first in the file, and the form says it's used for new EUR invoices

### COMP-15 Choosing an invoice number format · auto
Given a company with the prefix "AS"
When I choose the format "AS-1/2026" and yearly reset, and save
Then the file has the matching numbering pattern, prefix and reset; "Custom" lets me type the pattern;
"EX-01/26 · per client, yearly" counts per client with each client's prefix (`scope = "client"`),
and a client without its own prefix says it needs one

### COMP-16 My own fields · auto
Given a company
When I add a field "VAT office" with a value and save, then rename its label
Then the file keeps the field with the same key, so `{{identity.custom.vat_office}}` still works

### COMP-17 A company in use can't be deleted · auto
Given a company that a client or an invoice refers to
When I try to delete it
Then the app says why and lists them, and nothing changes

### COMP-18 Deleting a company moves it to the trash · auto
Given a default company nothing refers to, and another company
When I delete it and confirm
Then its folder is in the vault's trash, and the other company becomes the default

### COMP-19 A file I broke by hand is never overwritten · auto
Given a company file with a typo that makes it unreadable
When I open Companies
Then its card says it can't be read, with the line and "Show in Finder", and the file is untouched

### COMP-20 A file changed elsewhere while I edit · auto
Given I'm editing a company, and its file changes on another computer and syncs here
When I save
Then the app asks whether to reload the file or overwrite it, and writes nothing until I choose

### COMP-21 Opening a form puts the cursor in its first field · auto
Given the Companies screen
When I add a company, or open one
Then the cursor is in Name, and Tab moves through the fields in reading order

### COMP-22 A company chooses its paper size · auto
Given a company
When I set its Paper size to US Letter and save
Then `identity.toml` has `paper = "us-letter"`, and a company I never set reads A4 and writes no `paper`
