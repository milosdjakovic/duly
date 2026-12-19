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

fn vault_with(text: &str) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("clients/example-tech.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap(); // allow-direct-write
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, vault)
}

fn path() -> VaultPath {
    Client::path("example-tech").unwrap()
}

#[test]
fn the_documented_example_is_understood_and_later_keys_are_kept() {
    let doc = repo("docs/vault-format/client.md");
    let start = doc.find("```toml\n").unwrap() + 8;
    let end = start + doc[start..].find("```").unwrap();
    let client: Client = toml::from_str(&doc[start..end]).unwrap();

    assert_eq!(
        client.notes.as_deref(),
        Some("Thank you for your business.")
    );
    assert_eq!(
        client.contacts.as_ref().unwrap().to,
        ["accounts@example.co.uk"]
    );
    assert_eq!(
        client.numbering.as_ref().unwrap().prefix.as_deref(),
        Some("EX")
    );
    assert_eq!(client.terms.as_ref().unwrap().days, Some(21));
    assert_eq!(client.tax.as_deref(), Some("eu-reverse-charge"));
    assert_eq!(client.blocks, ["thank-you"]);
    assert!(client.exclude_blocks.is_empty());
    assert_eq!(client.language.as_deref(), Some("sr"));
    assert_eq!(client.date_format.as_deref(), Some("DD.MM.YYYY."));
    assert_eq!(client.number_format.as_deref(), Some("1.234,56"));
    assert_eq!(
        client.pdf.as_ref().and_then(|p| p.mode.as_deref()),
        Some("simple")
    );
    // Everything a later feature edits stays in the extras.
    let mut unknown: Vec<&String> = client.extra.0.keys().collect();
    unknown.sort();
    assert_eq!(unknown, ["format_version", "via_external_system"]);
    let email = client.email.as_ref().unwrap();
    assert_eq!(email.template.as_deref(), Some("example-weekly"));
    assert_eq!(email.account.as_deref(), Some("work-gmail"));
}

#[test]
fn the_sample_client_saves_back_unchanged() {
    let text = repo("fixtures/vaults/v8-sample/clients/example-tech.toml");
    let (_d, vault) = vault_with(&text);
    let client: Client = vault.load(&path()).unwrap().unwrap();
    assert_eq!(client.name, "EXAMPLE TECHNOLOGIES LTD");
    assert_eq!(vault.save(&path(), &client).unwrap(), Saved::Unchanged);
}

#[test]
fn a_client_file_name_must_be_a_plain_name() {
    assert_eq!(
        Client::path("example-tech").unwrap().as_str(),
        "clients/example-tech.toml"
    );
    assert!(Client::path("../etc").is_err());
    assert!(Client::path("Example").is_err());
}
