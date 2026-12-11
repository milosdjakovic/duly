# Vault behaviour

### VAULT-01 A crash during a save keeps the old file · auto
Given a client file in the vault
When the app is killed in the middle of saving it
Then the file still has its previous content, complete and readable

### VAULT-02 Hand-added fields stay with their item · auto
Given I typed my own field `my_note = "agreed by phone"` into the first invoice line, in a text editor
When I rename that line in the app and add another line, and save once
Then the renamed line still has `my_note = "agreed by phone"` and the new line doesn't

### VAULT-03 Hand-added fields survive reordering and deleting other items · auto
Given two items in a list, each with a field I typed by hand
When I swap them in the app, or delete one of them, and save
Then each remaining item keeps its own field

### VAULT-04 My comments in files survive the app's edits · auto
Given a file with `# comments` I wrote, above and next to values
When the app changes one of those values and saves
Then every comment is still there, next to the same value

### VAULT-05 Clearing a value in the app removes it from the file · auto
Given a file with an optional value, such as a note
When I clear it in the app and save
Then the key is gone from the file, and everything else is unchanged

### VAULT-06 Saving without changes doesn't touch the file · auto
Given a file the app has read
When it's saved without any change
Then the file isn't written, so sync services see no change

### VAULT-07 A file from a newer the app is never overwritten · auto
Given a file written by a newer version of the app
When this version opens or saves it
Then it says the app needs an update, and the file stays exactly as it was

### VAULT-08 Deleting moves files to the vault's trash · auto
Given a record in the vault
When I delete it, even twice in a row
Then each deleted version is in `.duly/trash/`, nothing is lost

### VAULT-09 A broken file is reported, not replaced · auto
Given a file I broke by hand (invalid TOML or a missing required field)
When the app opens or saves it
Then the app shows an error naming the file, and the file stays as I left it

### VAULT-10 Screens update when a file changes outside the app · auto
Given the Companies list is open
When I rename a company in its file with a text editor, or sync brings a change
Then the list shows the new name within about a second, without me doing anything

### VAULT-11 An open form I haven't touched takes the new values · auto
Given a company is open and I haven't changed anything
When its file changes outside the app
Then the form shows the new values, with a short note that they came from the file

### VAULT-12 An outside change never overwrites my unsaved edits · auto
Given I changed a company in the app and haven't saved
When its file changes outside the app
Then a bar says so at once, with "Load the new version" and "Keep editing"; my edits stay until I choose

### VAULT-13 The file of an open form disappears · auto
Given a company is open
When its file is deleted or moved outside the app
Then a bar says so, with "Save to put it back" and "Close"; nothing is recreated or discarded by itself

### VAULT-14 Quitting with unsaved edits asks first · auto
Given I changed a company and haven't saved
When I quit the app or close its window
Then it asks "Save changes?" with Save, Don't save and Cancel

### VAULT-15 Quitting really quits once answered · manual
Given the app asked about unsaved changes on quit
When I choose Save or Don't save
Then the app closes; with Cancel it stays open with my edits. Asked the same way for ⌘Q (menu Quit),
the Dock's Quit and the close button (checked 2026-12-07 in the running app with the dev driver)

### VAULT-16 The vault folder can't be reached · auto
Given a vault is open
When its folder goes away (drive unplugged, folder moved)
Then a bar says the vault folder can't be reached, the screens keep what they show, and the bar
goes away by itself when the folder is back

### VAULT-17 The app's own saves don't make screens jump · auto
Given I save a company
When the file change from that save comes back from the folder
Then the form stays as it is: no reload, no note, no bar

### VAULT-18 Files that can't be read update live · auto
Given the vault is open
When I break a company file by hand, and later fix it
Then the list of files that can't be read shows it, and later drops it, without reopening the vault

### VAULT-19 Files kept only in iCloud are downloaded when needed · auto
Given a file iCloud keeps only online (Optimise Mac Storage): a vault file, or a logo I pick
When the app reads it
Then the app asks iCloud for it and waits up to 15 seconds; if it still isn't there, the message
says it's in iCloud and to open it in Finder once

### EXP-01 Invoices as CSV · auto
Given invoices issued in a range of days
When I choose Settings → Export → Invoices as CSV and a folder
Then a CSV file is saved there with a row per invoice (number, company, client, dates, currency,
subtotal, tax, total, paid, owed, status), amounts as plain numbers; drafts are left out and a
file already there is never replaced

### EXP-02 PDFs by range · auto
Given sent invoices issued in a range of days
When I choose PDFs of sent invoices and a folder
Then each one's PDF (the very file that was sent, when it's still there) is saved in the folder;
a file already there stays, and the app says how many were saved and how many were there

### EXP-03 Backup and restore · auto
Given a vault
When I choose Back up the vault and a folder
Then the whole vault is saved there as one zip (without the app's own .duly folder); Restore a
backup unpacks one into an empty folder only, and that folder opens as a working vault

### EXP-04 Sync conflicts · auto
Given a sync service kept a copy beside a record (iCloud "name 2", Google Drive "name (1)",
Dropbox "conflicted copy", Syncthing "sync-conflict")
When I open Overview
Then it lists the file; Compare shows both texts side by side, and I keep this file or the copy;
the other goes to the vault's trash, so nothing is lost

### EXP-05 Duplicate numbers · auto
Given two invoices of one company with the same number
When I open Overview
Then it warns which number is on which invoices

## History (F034)

### HIST-01 Each change is one entry saying what changed · auto
Given I keep the vault's history (Settings → Vault → History)
When I save something in the app
Then one entry is recorded, in words ("Client example-tech changed", "Invoice AS-37/2026
created"), and the list shows it, latest first; saving with nothing new records nothing

### HIST-02 A hand edit is recorded as changed outside the app · auto
Given I keep the vault's history
When I, a sync service or an agent edits a file outside the app, also while the app is closed
Then the entry starts with "Changed outside the app", even for a file the app saved before

### HIST-03 The vault never gets a .git folder · auto
Given a vault in iCloud or Google Drive whose history I keep
When changes are recorded
Then the history is in the app's own folder on this computer, the vault has no `.git`, and the
app's hidden files and temporary files are never recorded

### HIST-04 Stopping asks whether to keep or delete the history · auto
Given I keep the vault's history
When I stop keeping it
Then I'm asked to keep what's recorded (starting again goes on from it) or delete it

### HIST-05 Pushing goes only to the repository I name · auto
Given I keep the vault's history
When I name my own repository and push, now or after each change
Then the history goes there with my own git and credentials; nothing is pushed before I name one,
and a failed push says why
