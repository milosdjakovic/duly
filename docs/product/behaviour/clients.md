# Clients behaviour: the people and companies I invoice

A client is one file, `clients/<file name>.toml` (format: `docs/vault-format/client.md`).

### CLIENT-01 No clients yet · auto
Given a vault without clients
When I open Clients
Then I see "No clients yet." and an "New client" button, and the ? button at the top right says what a client is

### CLIENT-02 Adding a client needs only a name · auto
Given I clicked "New client"
When I type the name "Example Technologies Ltd" and save
Then `clients/example-technologies-ltd.toml` exists with that name and nothing else I didn't fill
in, and the client is in the list

### CLIENT-03 Two clients with the same name · auto
Given a client "Example Ltd"
When I add another client with the same name
Then it gets its own file `example-ltd-2.toml`, and the first one is unchanged

### CLIENT-04 Renaming keeps the file name · auto
Given the client "Example Ltd" in `example-ltd.toml`
When I rename it and save
Then the name changes in the file and the file is still `example-ltd.toml`

### CLIENT-05 Finding a client · auto
Given several clients
When I press ⌘O (or ⌘K) and type part of a name, a country or a tag
Then the matching clients are listed and Enter opens one; the clients list itself has no search
box, and each row shows its country and currency

### CLIENT-06 Billed from: only when there's a choice · auto
Given one company, I add a client
Then there is no "Billed from" field and the file names no company;
with two companies, a new client has the default company chosen, and I can pick the other

### CLIENT-07 Who gets the invoice email · auto
Given a client
When I type addresses in To and press Enter, and add a copy with "Add copy"
Then the file has them under `[contacts]` as `to`, `cc` and `bcc`, and empty lists aren't written

### CLIENT-08 Invoice settings fall back to my defaults · auto
Given a client with nothing set under "Invoice settings for this client"
When I open that section
Then each field shows the default it uses; filling in payment days or own invoice numbers writes
only those keys, and clearing them removes them again

### CLIENT-09 ID labels are suggested for the client's country · auto
Given a client in Germany
When I add an ID field
Then "VAT number" is suggested, and I can type any other label

### CLIENT-10 Settings of later features are kept · auto
Given a client file with keys the app doesn't edit yet (tax, `[pdf]`, `[email]`, a comment)
When I change the client's name and save
Then those keys and the comment are still in the file, unchanged

### CLIENT-11 Deleting a client moves it to the trash · auto
Given a client no invoice names
When I delete it and confirm
Then its file is in the vault's trash and the client is gone from the list

### CLIENT-12 A client in use can't be deleted · auto
Given a client that an invoice, a schedule or a service's client rate names
When I try to delete it
Then the app says how many invoices and which files name it, and nothing changes

### CLIENT-13 A file I broke by hand is never overwritten · auto
Given a client file with a typo that makes it unreadable
When I open Clients
Then its card says it can't be read, with the line and "Show in Finder", and the file is untouched

### CLIENT-14 Unsaved changes and outside changes, as for companies · auto
Given I'm editing a client
When I try to leave with unsaved changes, or the file changes outside the app, or I press ⌘S
Then the app asks Save, Don't save or Cancel; the form reloads or shows a bar as for companies
(VAULT-11…14); ⌘S saves. Opening the form puts the cursor in Name
