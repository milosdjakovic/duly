//! Format 7 → 8: languages per client (#10). A client and vault.toml may have `number_format`
//! (text, an example such as `1.234,56`), and a sent invoice's `[snapshot]` keeps the `language`,
//! `date_format` and `number_format` it was issued in. All new and optional: a v7 vault reads as it
//! did, a v7 invoice printing in its client's language and formats of now. A v7 file could hold one
//! of these keys already, typed by hand: kept when it is text, as v8 reads it, and moved to
//! `<key>_v7` when it isn't, so the file still reads and nothing is lost.

use toml_edit::{DocumentMut, TableLike};

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    match kind {
        "client" | "vault" => fix(doc.as_table_mut(), &["number_format"]),
        "invoice" => {
            if let Some(snapshot) = doc.get_mut("snapshot").and_then(|s| s.as_table_like_mut()) {
                fix(snapshot, &["language", "date_format", "number_format"]);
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
            table.insert(&format!("{key}_v7"), item);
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
    fn hand_written_format_keys_that_arent_text_are_kept_under_another_name() {
        assert_eq!(
            run("client", "name = \"A\"\nnumber_format = 1234.56\n"),
            "name = \"A\"\nnumber_format_v7 = 1234.56\n"
        );
        assert_eq!(
            run("vault", "number_format = 2\n"),
            "number_format_v7 = 2\n"
        );
        assert_eq!(
            run(
                "invoice",
                "[snapshot]\nlanguage = 1\ndate_format = \"D.M.YYYY\"\n"
            ),
            "[snapshot]\ndate_format = \"D.M.YYYY\"\nlanguage_v7 = 1\n"
        );
        // Text is what v8 reads; other kinds don't change.
        let text = "name = \"A\"\nnumber_format = \"1.234,56\"\n";
        assert_eq!(run("client", text), text);
        assert_eq!(
            run("identity", "number_format = 3\n"),
            "number_format = 3\n"
        );
    }
}
