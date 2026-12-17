# v6-sample

A fictional vault in format version 6: v5-sample with the new version number. Format 6 lets an
email account save a copy of what it sends to its Sent folder over IMAP (`save_to_sent`,
`imap_host`, `imap_port`, `sent_folder`); this sample has no email account, so it reads as v5 did.
v5 let a company choose its PDF's paper. Every name, number and address is made up. Tests copy it
to a temp folder; never write to it directly. Keep it when the format moves on: migration tests
read every fixture vault.
