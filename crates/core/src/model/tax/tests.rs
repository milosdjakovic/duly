use std::fs;
use std::path::Path;

use super::*;
use crate::vault::{FileVault, Saved, Vault};

fn repo(path: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path),
    )
    .unwrap()
}

#[test]
fn the_documented_example_is_fully_understood() {
    let doc = repo("docs/vault-format/tax.md");
    let start = doc.find("```toml\n").unwrap() + 8;
    let end = start + doc[start..].find("```").unwrap();
    let file: TaxFile = toml::from_str(&doc[start..end]).unwrap();
    assert_eq!(file.extra.0.keys().collect::<Vec<_>>(), ["format_version"]);
    assert_eq!(file.default.as_deref(), Some("rs-not-vat-registered"));
    assert_eq!(file.codes.len(), 3);
    assert!(
        file.codes
            .iter()
            .all(|c| c.extra.is_empty() && c.when.as_ref().is_none_or(|w| w.extra.is_empty()))
    );
    let abroad = file.code("rs-services-abroad").unwrap();
    assert!(!abroad.counts());
    assert_eq!(abroad.rate(), 0);
    assert_eq!(file.code("rs-standard").unwrap().rate(), 2000);
    assert!(file.code("rs-standard").unwrap().counts());
}

#[test]
fn the_sample_tax_codes_save_back_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let text = repo("fixtures/vaults/v4-sample/tax.toml");
    fs::write(dir.path().join("tax.toml"), &text).unwrap(); // allow-direct-write
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    let file: TaxFile = vault.load(&TaxFile::path()).unwrap().unwrap();
    assert_eq!(
        vault.save(&TaxFile::path(), &file).unwrap(),
        Saved::Unchanged
    );
}

#[test]
fn a_rule_matches_when_every_list_given_matches() {
    let when = TaxWhen {
        countries: vec!["RS".into()],
        identities: vec!["acme-studio".into()],
        ..Default::default()
    };
    assert!(when.matches(Some("RS"), Some("acme-studio")));
    assert!(when.matches(Some("rs"), Some("acme-studio")));
    assert!(!when.matches(Some("DE"), Some("acme-studio")));
    assert!(!when.matches(Some("RS"), Some("other")));
    assert!(!when.matches(None, Some("acme-studio")));

    let abroad = TaxWhen {
        not_countries: vec!["RS".into()],
        ..Default::default()
    };
    assert!(abroad.matches(Some("DE"), None));
    assert!(abroad.matches(None, None));
    assert!(!abroad.matches(Some("RS"), None));

    let mut later = abroad.clone();
    later
        .extra
        .0
        .insert("tags".into(), toml::Value::Array(vec![]));
    assert!(
        !later.matches(Some("DE"), None),
        "a rule the app can't read never matches"
    );
}
