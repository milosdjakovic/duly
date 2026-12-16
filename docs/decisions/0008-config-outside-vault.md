# 0008 App config in the OS config folder; vault is visible and user-chosen
Status: Accepted
Date: 2026-12-06

**Options:** Hidden `~/.duly/` for everything; OS config folder + visible vault.
**Decision:** Per-machine config in the OS config folder (`dirs`); vault anywhere the user picks,
suggested `~/Documents/Duly/`.
**Why:** Hidden folders are hard to find, back up and sync (iCloud only syncs its own area).
Many Macs already sync `~/Documents` to iCloud.
