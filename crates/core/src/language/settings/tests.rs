use std::collections::BTreeMap;
use std::fs;

use super::*;
use crate::language::tests::{pdf_text, write};
use crate::pdf::tests::{draft, sample};

fn words(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

fn done(change: Change) -> String {
    match change {
        Change::Done { revision } => revision,
        Change::ChangedOnDisk => panic!("changed on disk"),
    }
}

// scenario: LANG-08
#[test]
fn settings_sets_the_vaults_defaults() {
    let (dir, vault) = sample();
    let d = load_defaults(&vault).unwrap();
    assert_eq!(
        (
            d.language.as_str(),
            d.date_format.as_str(),
            d.number_format.as_str()
        ),
        ("en", "DD/MM/YYYY", "1,234.56")
    );
    done(save_defaults(&vault, "en", "MM/DD/YYYY", "1.234,56", &d.revision).unwrap());
    let text = fs::read_to_string(dir.path().join("vault.toml")).unwrap();
    for line in [
        "# Fictional sample vault for tests.",
        "date_format = \"MM/DD/YYYY\"",
        "number_format = \"1.234,56\"",
        "language = \"en\"",
        "[country_groups]",
        "# default for placeholders",
    ] {
        assert!(text.contains(line), "{line} in {text}");
    }
    let e = defaults_example(
        "en",
        "MM/DD/YYYY",
        "1.234,56",
        crate::pdf::tests::day("2026-12-08"),
    );
    assert_eq!(
        (e.date.as_str(), e.amount.as_str()),
        ("12/08/2026", "1.450,00 EUR")
    );
    let e = defaults_example("sr", "", "", crate::pdf::tests::day("2026-12-08"));
    assert_eq!(e.amount, "1.450,00 EUR");
    assert!(
        defaults_example("en", "", "lots", crate::pdf::tests::day("2026-12-08"))
            .problem
            .is_some()
    );
    // A stale form changes nothing; a format Duly can't read, or a bad code, says why.
    assert_eq!(
        save_defaults(&vault, "sr", "", "", &d.revision).unwrap(),
        Change::ChangedOnDisk
    );
    let now = load_defaults(&vault).unwrap().revision;
    let err = save_defaults(&vault, "en", "", "lots", &now)
        .unwrap_err()
        .to_string();
    assert!(err.contains("Not a number format"), "{err}");
    let err = save_defaults(&vault, "Deutsch!", "", "", &now)
        .unwrap_err()
        .to_string();
    assert!(err.contains("language code"), "{err}");
    // Blank ones are taken out, so the language decides.
    done(save_defaults(&vault, "sr", "", "", &now).unwrap());
    let d = load_defaults(&vault).unwrap();
    assert_eq!((d.language.as_str(), d.number_format.as_str()), ("sr", ""));
}

// scenario: LANG-09
#[test]
fn settings_changes_a_languages_words() {
    let (dir, vault) = sample();
    let en = load_words(&vault, "en").unwrap();
    assert!(en.built_in && !en.file);
    let to = en.words.iter().find(|w| w.key == "to").unwrap();
    assert_eq!((to.standard.as_str(), to.value.as_deref()), ("TO", None));
    assert!(to.capitals);
    assert!(en.words.iter().any(|w| w.key == "statement.title"));

    done(
        save_words(
            &vault,
            "en",
            &words(&[("to", "Bill to"), ("invoice", " ")]),
            &en.revision,
        )
        .unwrap(),
    );
    let path = dir.path().join("templates/pdf/labels/en.toml");
    assert_eq!(fs::read_to_string(&path).unwrap(), "to = \"Bill to\"\n");
    assert!(pdf_text(&vault, &draft(&vault).invoice).contains("BILL TO"));

    // Keys and comments Duly doesn't know stay; a word made blank goes.
    write(
        dir.path(),
        "templates/pdf/labels/en.toml",
        "# mine\nfooter_note = \"x\"\nto = \"A\"\n",
    );
    let en = load_words(&vault, "en").unwrap();
    assert_eq!(
        en.words
            .iter()
            .find(|w| w.key == "to")
            .unwrap()
            .value
            .as_deref(),
        Some("A")
    );
    done(
        save_words(
            &vault,
            "en",
            &words(&[("to", ""), ("statement.title", "ACCOUNT STATEMENT")]),
            &en.revision,
        )
        .unwrap(),
    );
    let text = fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("# mine") && text.contains("footer_note = \"x\""),
        "{text}"
    );
    assert!(!text.contains("to = "), "{text}");
    assert!(
        text.contains("[statement]\ntitle = \"ACCOUNT STATEMENT\""),
        "{text}"
    );
    assert_eq!(
        save_words(&vault, "en", &words(&[]), &en.revision).unwrap(),
        Change::ChangedOnDisk
    );

    // Built-in words: the file goes to the trash.
    let en = load_words(&vault, "en").unwrap();
    done(delete_words(&vault, "en", &en.revision).unwrap());
    assert!(!path.exists());
    assert!(!load_words(&vault, "en").unwrap().file);
}

// scenario: LANG-10
#[test]
fn settings_adds_a_language() {
    let (dir, vault) = sample();
    let de = load_words(&vault, "de").unwrap();
    assert!(!de.built_in && !de.file);
    let invoice = de.words.iter().find(|w| w.key == "invoice").unwrap();
    assert_eq!(invoice.standard, "INVOICE");
    done(
        save_words(
            &vault,
            "de",
            &words(&[("invoice", "RECHNUNG")]),
            &de.revision,
        )
        .unwrap(),
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("templates/pdf/labels/de.toml")).unwrap(),
        "invoice = \"RECHNUNG\"\n"
    );
    let codes: Vec<_> = crate::language::languages(&vault)
        .unwrap()
        .into_iter()
        .map(|l| l.code)
        .collect();
    assert_eq!(codes, ["en", "sr", "de"]);
    // Adding it again, as new, doesn't write over it.
    assert_eq!(
        save_words(&vault, "de", &words(&[("invoice", "X")]), &de.revision).unwrap(),
        Change::ChangedOnDisk
    );
    let err = load_words(&vault, "Deutsch!").unwrap_err().to_string();
    assert!(err.contains("language code"), "{err}");
    // Serbian's own words are what a blank Serbian word falls back to.
    let sr = load_words(&vault, "sr").unwrap();
    assert_eq!(
        sr.words
            .iter()
            .find(|w| w.key == "invoice")
            .unwrap()
            .standard,
        "FAKTURA"
    );
}
