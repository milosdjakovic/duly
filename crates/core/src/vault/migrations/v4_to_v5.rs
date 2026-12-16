//! Format 4 → 5: a company may have `paper`, the PDF's paper (`a4`, `us-letter`), and an issued
//! invoice's snapshot records the paper it was issued on. Both are new and optional: a v4 file
//! reads as A4, which every PDF before v5 was. A v4 company could hold `paper` already, typed by
//! hand: kept as it is when it's text, and moved to `paper_v4` when it isn't, so the file still
//! reads and nothing is lost.

use toml_edit::DocumentMut;

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    if kind == "identity"
        && doc.get("paper").is_some_and(|v| v.as_str().is_none())
        && let Some(item) = doc.remove("paper")
    {
        doc.insert("paper_v4", item);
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
    fn a_hand_written_paper_that_isnt_text_is_kept_under_another_name() {
        assert_eq!(
            run("identity", "name = \"A\"\npaper = 4\n"),
            "name = \"A\"\npaper_v4 = 4\n"
        );
        // Text is a paper name, as v5 reads it; other kinds don't change.
        let text = "name = \"A\"\npaper = \"us-letter\"\n";
        assert_eq!(run("identity", text), text);
        assert_eq!(run("client", "paper = 4\n"), "paper = 4\n");
    }
}
