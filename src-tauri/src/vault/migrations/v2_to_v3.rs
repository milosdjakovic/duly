//! Format 2 → 3 (F032, decision 0026): a company may have `tax_abroad`, an invoice `tax`. Both
//! are new and optional, and a v2 company's `tax` keeps its meaning (every client gets it when
//! there's no `tax_abroad`). A v2 file could hold either key already, typed by hand: kept as it
//! is when it's text (it then means what v3 says), and moved to `<key>_v2` when it isn't, so the
//! file still reads and nothing is lost.

use toml_edit::DocumentMut;

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    let key = match kind {
        "identity" => "tax_abroad",
        "invoice" => "tax",
        _ => return Ok(()),
    };
    if doc.get(key).is_some_and(|v| v.as_str().is_none())
        && let Some(item) = doc.remove(key)
    {
        doc.insert(&format!("{key}_v2"), item);
    }
    Ok(())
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
    fn a_hand_written_key_that_isnt_text_is_kept_under_another_name() {
        assert_eq!(
            run("identity", "name = \"A\"\ntax_abroad = 3\n"),
            "name = \"A\"\ntax_abroad_v2 = 3\n"
        );
        assert_eq!(
            run("invoice", "tax = { rate = 20 }\n"),
            "tax_v2 = { rate = 20 }\n"
        );
        // Text is a code, as v3 reads it; other kinds and keys don't change.
        let text = "name = \"A\"\ntax_abroad = \"x\"\n";
        assert_eq!(run("identity", text), text);
        assert_eq!(run("client", "tax_abroad = 3\n"), "tax_abroad = 3\n");
    }
}
