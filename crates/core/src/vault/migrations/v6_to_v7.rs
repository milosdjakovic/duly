//! Format 6 → 7: quotes (#7). A quote is an invoice file with `kind = "quote"` in `quotes/`, and
//! may have `valid_until` (a date); an invoice made from one names it in `quote` (its number); a
//! company's `[numbering]` may have `quote_pattern`. All new and optional: a v6 vault reads as it
//! did, with no quotes. A v6 file could hold one of these keys already, typed by hand: kept when it
//! is text, as v7 reads it, and moved to `<key>_v6` when it isn't, so the file still reads and
//! nothing is lost.

use toml_edit::{DocumentMut, TableLike};

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    match kind {
        "invoice" => fix(doc.as_table_mut(), &["valid_until", "quote"]),
        "identity" => {
            if let Some(numbering) = doc.get_mut("numbering").and_then(|n| n.as_table_like_mut()) {
                fix(numbering, &["quote_pattern"]);
            }
        }
        _ => {}
    }
    Ok(())
}

fn fix(table: &mut dyn TableLike, keys: &[&str]) {
    for key in keys {
        if table.get(key).is_some_and(|v| v.as_str().is_none())
            && let Some(item) = table.remove(key)
        {
            table.insert(&format!("{key}_v6"), item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(kind: &str, text: &str) -> String {
        let mut doc: DocumentMut = text.parse().unwrap();
        migrate(kind, &mut doc).unwrap();
        doc.to_string()
    }

    #[test]
    fn hand_written_quote_keys_that_arent_text_are_kept_under_another_name() {
        assert_eq!(
            run("invoice", "valid_until = 2027-01-09\nquote = 3\n"),
            "valid_until_v6 = 2027-01-09\nquote_v6 = 3\n"
        );
        assert_eq!(
            run(
                "identity",
                "name = \"A\"\n\n[numbering]\nquote_pattern = 1\n"
            ),
            "name = \"A\"\n\n[numbering]\nquote_pattern_v6 = 1\n"
        );
        // Text is what v7 reads; other kinds don't change.
        let text = "valid_until = \"2027-01-09\"\nquote = \"Q-01/2026\"\n";
        assert_eq!(run("invoice", text), text);
        assert_eq!(run("client", "quote = 3\n"), "quote = 3\n");
    }
}
