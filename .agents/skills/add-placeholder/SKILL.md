---
name: add-placeholder
description: Use when adding a new {{placeholder}} to the template engine (line descriptions, emails, file paths, invoice numbers, PDF templates).
---
# Add a placeholder

1. Add it to the table in `docs/vault-format/custom-fields.md` with an example value.
2. Implement it in `crates/core/src/placeholders/` in the context builder, not as a special case in
   the renderer. Values that depend on the client's date format or language must use them.
3. Missing data renders as empty text and adds a warning to the render result (shown in previews).
4. Unit tests: normal value, missing value, a format modifier if one applies.
5. If it is useful in the UI's placeholder picker, add it to the picker list (same source as the docs table).
