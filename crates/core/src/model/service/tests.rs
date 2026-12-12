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
    let doc = repo("docs/vault-format/service.md");
    let start = doc.find("```toml\n").unwrap() + 8;
    let end = start + doc[start..].find("```").unwrap();
    let list: ServiceList = toml::from_str(&doc[start..end]).unwrap();
    assert_eq!(list.extra.0.keys().collect::<Vec<_>>(), ["format_version"]);
    assert_eq!(list.services.len(), 2);
    let sd = &list.services[0];
    assert_eq!(sd.slug, "software-development");
    assert_eq!(sd.unit.as_deref(), Some("week"));
    assert_eq!(sd.rate, Some(30000));
    assert_eq!(sd.tax.as_deref(), Some("rs-services-abroad"));
    assert!(list.services.iter().all(|s| s.extra.is_empty()));
    assert_eq!(list.services[1].rate, None);
    assert_eq!(list.client_rates[0].rate, Some(25000));
    assert!(list.client_rates[0].extra.is_empty());
}

#[test]
fn the_sample_price_list_saves_back_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let text = repo("fixtures/vaults/v4-sample/services.toml");
    fs::write(dir.path().join("services.toml"), &text).unwrap(); // allow-direct-write
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    let list: ServiceList = vault.load(&ServiceList::path()).unwrap().unwrap();
    assert_eq!(
        list.services[0].extra.0["internal_ref"].as_str(),
        Some("SD-1")
    );
    assert_eq!(
        vault.save(&ServiceList::path(), &list).unwrap(),
        Saved::Unchanged
    );
}
