//! Format 1 → 2 (F031, decision 0015): `vault.toml`'s `[[note_groups]]` become
//! `[country_groups]`. The notes themselves become block files, which a pure function on one
//! document can't write: the open step `blocks::adopt_note_groups` does that and then drops
//! `note_groups`, so they stay in the file until their blocks exist. Other kinds don't change.

use toml_edit::{DocumentMut, Item, Table, value};

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    if kind != "vault" {
        return Ok(());
    }
    let Some(groups) = doc.get("note_groups") else {
        return Ok(());
    };
    // `[[note_groups]]` or the inline `note_groups = [{…}]`: both were valid v1. Any other shape
    // is left as it is (an unknown key the app keeps), never a reason the file can't be read.
    let tables: Vec<&dyn toml_edit::TableLike> = if let Some(a) = groups.as_array_of_tables() {
        a.iter().map(|t| t as &dyn toml_edit::TableLike).collect()
    } else if let Some(a) = groups.as_array() {
        a.iter()
            .filter_map(|v| v.as_inline_table())
            .map(|t| t as &dyn toml_edit::TableLike)
            .collect()
    } else {
        Vec::new()
    };
    let mut found = Vec::new();
    for group in tables {
        let Some(name) = group.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        let countries = group
            .get("countries")
            .and_then(|c| c.as_array())
            .cloned()
            .unwrap_or_default();
        found.push((name.to_owned(), countries));
    }
    if found.is_empty() {
        return Ok(());
    }
    if !doc.contains_key("country_groups") {
        doc.insert("country_groups", Item::Table(Table::new()));
    }
    let table = doc["country_groups"]
        .as_table_mut()
        .ok_or("country_groups must be a table")?;
    for (name, countries) in found {
        // A group the file already has (hand-written) wins.
        if !table.contains_key(&name) {
            table.insert(&name, value(countries));
        }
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

    // scenario: INV-05
    #[test]
    fn note_groups_become_country_groups_and_stay_for_the_open_step() {
        let out = run(
            "vault",
            "name = \"A\"\n\n[[note_groups]]\nname = \"eu\"\ncountries = [\"AT\", \"DE\"]\nnote = \"Hi\"\n",
        );
        let doc: DocumentMut = out.parse().unwrap();
        let eu = doc["country_groups"]["eu"].as_array().unwrap();
        assert_eq!(
            eu.iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>(),
            ["AT", "DE"]
        );
        assert_eq!(doc["note_groups"][0]["note"].as_str(), Some("Hi"));
    }

    #[test]
    fn inline_note_groups_are_read_too_and_an_odd_shape_is_left_alone() {
        let out = run(
            "vault",
            "note_groups = [{ name = \"eu\", countries = [\"DE\"], note = \"N\" }]\n",
        );
        assert!(out.contains("[country_groups]\neu = [\"DE\"]"), "{out}");
        assert_eq!(run("vault", "note_groups = 3\n"), "note_groups = 3\n");
    }

    #[test]
    fn an_existing_group_wins_and_other_kinds_are_untouched() {
        let out = run(
            "vault",
            "[country_groups]\neu = [\"FR\"]\n\n[[note_groups]]\nname = \"eu\"\ncountries = [\"DE\"]\n",
        );
        assert!(out.contains("eu = [\"FR\"]"), "{out}");
        let client = "name = \"C\"\nnote_groups = 1\n";
        assert_eq!(run("client", client), client);
        assert_eq!(run("vault", "name = \"A\"\n"), "name = \"A\"\n");
    }
}
