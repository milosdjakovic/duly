# Setup behaviour: first run, opening and switching vaults

### SETUP-01 First start shows the welcome screen · auto
Given the app has never opened a vault on this computer
When I start it
Then I see the welcome screen with "Create a new vault", "Open an existing vault" and no recent vaults

### SETUP-02 Creating a vault · auto
Given the welcome screen
When I create a vault named "Invoices" in an empty or new folder
Then the folder has `vault.toml` with that name, plus `AGENTS.md` and `CLAUDE.md` for AI agents,
and the vault is open and first in my recent vaults

### SETUP-03 Creating where a vault already exists · auto
Given a folder that already has `vault.toml`
When I choose it as the location for a new vault
Then the app offers to open that vault instead, and writes nothing

### SETUP-04 Creating inside a folder with other files asks first · auto
Given a folder with other files in it and no `vault.toml`
When I choose it as the location for a new vault
Then the app asks "Create the vault inside this folder?" and writes nothing until I confirm

### SETUP-05 Restart reopens the last vault · auto
Given I had a vault open when I quit
When I start the app again
Then that vault is open, without the welcome screen

### SETUP-06 The last vault can't be found · auto
Given the last vault's folder was moved, or its drive isn't connected
When I start the app
Then I see the welcome screen with "Couldn't open <name> at <path>" and Try again, Locate and
Open another; the vault stays in my recent list, marked missing; nothing is created or switched

### SETUP-07 Opening a folder that isn't a vault · auto
Given a folder with no `vault.toml` and none of the vault's folders
When I open it
Then the app says it isn't a vault yet and offers "Make it a vault", which adds only `vault.toml`
and the agent guide, and touches no other file

### SETUP-08 Opening a damaged vault · auto
Given a folder with the vault's folders (clients, invoices…) but `vault.toml` missing or unreadable
When I open it
Then I see what was found (for example "12 invoices, 3 clients"), the error with its line, and
Repair; Repair keeps the unreadable file as `vault.toml.broken-<date>` and writes a fresh `vault.toml`

### SETUP-09 A vault from a newer version isn't opened · auto
Given a vault whose `vault.toml` was written by a newer version of the app
When I open it
Then the app says it needs an update, doesn't open the vault, and changes no file

### SETUP-10 Unreadable files are reported, never rewritten · auto
Given an open vault with one file I broke by hand (a typo in its TOML)
When the vault opens
Then the app lists that file with the error and its line, and doesn't change it

### SETUP-11 The agent guide keeps my additions · auto
Given my own rules written in `AGENTS.md`, outside the app's marked section
When the app updates its section
Then my rules are still there, unchanged; if I deleted the file, the app doesn't bring it back
until I press "Restore agent guide" in Settings → Vault

### SETUP-12 Recent vaults · auto
Given I have opened several vaults
When I look at the recent list
Then it shows at most 10, the latest first; removing one only removes it from the list, its folder
stays as it was

### SETUP-13 Switching vaults in settings · auto
Given a vault is open
When I go to Settings → Vault
Then I see its name and path, "Show in Finder" (Explorer, Files), and "Switch vault", which opens
the welcome screen; the next start opens the vault I switched to

### APP-01 Appearance · auto
Given any vault, or none
When I choose a Theme (System, Light or Dark) in Settings → Appearance
Then the window changes at once, with no Save, and keeps the choice after a restart; it's kept
for this computer only, in the app's config, never in the vault. "System" is the
default and follows the system as it changes

### APP-02 The first frame is in my theme · auto
Given the theme is Dark (chosen, or the system's)
When the app starts or restarts
Then the window appears only once the page has painted, already dark: never a white frame first.
If the page never loads, the window still shows after 10 seconds
