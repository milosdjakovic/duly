# v4-sample

A fictional vault in format version 4: v3-sample with the new version number. Format 4 turns a
company's `[tax_threshold]` into a list, `[[tax_thresholds]]`, and lets a payment record what
arrived in another currency (decision 0029); this sample has neither, so it reads as v3 did.
v3 was v2-sample with `tax_abroad` on its company (decision 0026). Every name, number and
address is made up. Tests copy it to a temp folder; never write to it directly. Keep it when the
format moves on: migration tests read every fixture vault.
