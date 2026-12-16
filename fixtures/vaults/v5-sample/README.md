# v5-sample

A fictional vault in format version 5: v4-sample with the new version number. Format 5 lets a
company choose its PDF's paper, `paper`, and an issued invoice's snapshot record the paper it was
issued on; this sample has neither, so it reads as v4 did, on A4. v4 turned a company's
`[tax_threshold]` into `[[tax_thresholds]]` (decision 0029). Every name, number and address is
made up. Tests copy it to a temp folder; never write to it directly. Keep it when the format moves
on: migration tests read every fixture vault.
