# v8-sample

A fictional vault in format version 8: v7-sample with the new version number and a vault-wide
`number_format`. Format 8 adds `number_format` to clients and vault.toml, and a sent invoice's
snapshot keeps the language, date format and number format it was issued in. v7 added quotes; v6
let an email account save a copy of what it sends to its Sent folder; v5 let a company choose its
PDF's paper. Every name, number and address is made up. Tests copy it to a temp folder; never write
to it directly. Keep it when the format moves on: migration tests read every fixture vault.
