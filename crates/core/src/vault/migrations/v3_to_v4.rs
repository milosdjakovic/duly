//! Format 3 → 4 (F043, decision 0029): a company's `[tax_threshold]` becomes the first of a list,
//! `[[tax_thresholds]]`, with `basis = "supplied"` so it counts what it counted. A v3 file that
//! has `tax_thresholds` typed by hand keeps it as `tax_thresholds_v3`; a `tax_threshold` that
//! isn't a table is kept as `tax_threshold_v3`. Payments' `received` and `received_currency` are
//! new and optional: nothing to move.

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value, value};

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    if kind != "identity" {
        return Ok(());
    }
    if let Some(item) = doc.remove("tax_thresholds") {
        doc.insert("tax_thresholds_v3", item);
    }
    let Some(item) = doc.remove("tax_threshold") else {
        return Ok(());
    };
    let table = match item {
        Item::Table(t) => t,
        Item::Value(Value::InlineTable(t)) => {
            let mut t = t.into_table();
            t.set_implicit(false);
            t
        }
        other => {
            doc.insert("tax_threshold_v3", other);
            return Ok(());
        }
    };
    let mut table: Table = table;
    if !table.contains_key("basis") {
        table.insert("basis", value("supplied"));
    }
    let mut list = ArrayOfTables::new();
    list.push(table);
    doc.insert("tax_thresholds", Item::ArrayOfTables(list));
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

    // scenario: TAX-15
    #[test]
    fn the_one_limit_becomes_a_list_of_one_that_counts_what_it_did() {
        let out = run(
            "identity",
            "name = \"A\"\n\n[tax_threshold]\namount = 800000000\ncurrency = \"RSD\"\nwindow = \"rolling\"\nmonths = 12\n",
        );
        assert_eq!(
            out,
            "name = \"A\"\n\n[[tax_thresholds]]\namount = 800000000\ncurrency = \"RSD\"\nwindow = \"rolling\"\nmonths = 12\nbasis = \"supplied\"\n"
        );
        // Written inline, it's a table too.
        let out = run(
            "identity",
            "name = \"A\"\ntax_threshold = { amount = 5, currency = \"EUR\" }\n",
        );
        let doc: DocumentMut = out.parse().unwrap();
        let list = doc["tax_thresholds"].as_array_of_tables().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list.get(0).unwrap()["amount"].as_integer(), Some(5));
        assert_eq!(list.get(0).unwrap()["basis"].as_str(), Some("supplied"));
        assert!(doc.get("tax_threshold").is_none());
    }

    #[test]
    fn odd_keys_are_kept_under_another_name_and_other_files_dont_change() {
        let out = run(
            "identity",
            "name = \"A\"\ntax_threshold = 3\ntax_thresholds = \"x\"\n",
        );
        assert_eq!(
            out,
            "name = \"A\"\ntax_thresholds_v3 = \"x\"\ntax_threshold_v3 = 3\n"
        );
        let text = "name = \"A\"\n\n[tax_threshold]\namount = 1\n";
        assert_eq!(run("client", text), text);
        assert_eq!(run("identity", "name = \"A\"\n"), "name = \"A\"\n");
    }
}
