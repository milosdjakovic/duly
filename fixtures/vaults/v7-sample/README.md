# v7-sample

A fictional vault in format version 7: v6-sample with the new version number and one sent quote.
Format 7 adds quotes (`quotes/`, `kind = "quote"`, `valid_until`), the quote an invoice was made
from (`quote`), and a company's `quote_pattern`. v6 let an email account save a copy of what it
sends to its Sent folder; v5 let a company choose its PDF's paper. Every name, number and address
is made up. Tests copy it to a temp folder; never write to it directly. Keep it when the format
moves on: migration tests read every fixture vault.
