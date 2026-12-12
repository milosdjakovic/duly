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
    let file = dir.path().join("identities/acme-studio/identity.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap(); // allow-direct-write
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, vault)
}

fn path() -> VaultPath {
    Identity::path("acme-studio").unwrap()
}

#[test]
fn the_documented_example_is_fully_understood() {
    let doc = repo("docs/vault-format/identity.md");
    let start = doc.find("```toml\n").unwrap() + 8;
    let end = start + doc[start..].find("```").unwrap();
    let identity: Identity = toml::from_str(&doc[start..end]).unwrap();

    // Only the version is left to the extras.
    let mut unknown: Vec<&String> = identity.extra.0.keys().collect();
    unknown.sort();
    assert_eq!(unknown, ["format_version"]);
    let sending = identity.sending.as_ref().unwrap();
    assert_eq!(sending.account.as_deref(), Some("work-gmail"));
    assert_eq!(sending.template.as_deref(), Some("default"));
    assert_eq!(identity.tax.as_deref(), Some("rs-not-vat-registered"));
    let threshold = &identity.tax_thresholds[0];
    assert_eq!(threshold.amount, Some(800_000_000));
    assert_eq!(threshold.currency.as_deref(), Some("RSD"));
    assert_eq!(threshold.window.as_deref(), Some("rolling"));
    assert_eq!(threshold.months, Some(12));
    assert_eq!(threshold.basis.as_deref(), Some("paid"));
    assert_eq!(threshold.label.as_deref(), Some("Last 12 months"));
    assert!(threshold.extra.is_empty());
    assert!(identity.ids.iter().all(|i| i.extra.is_empty()));
    assert!(
        identity
            .payment_accounts
            .iter()
            .all(|a| a.extra.is_empty() && a.fields.iter().all(|f| f.extra.is_empty()))
    );
    assert!(identity.numbering.as_ref().unwrap().extra.is_empty());
    assert!(identity.custom.iter().all(|c| c.extra.is_empty()));
    assert_eq!(identity.payment_accounts.len(), 2);
    assert_eq!(identity.custom[0].show_on_pdf.as_deref(), Some("from"));
}

#[test]
fn the_sample_company_saves_back_unchanged() {
    let text = repo("fixtures/vaults/v4-sample/identities/acme-studio/identity.toml");
    let (_d, vault) = vault_with(&text);
    let identity: Identity = vault.load(&path()).unwrap().unwrap();
    assert_eq!(identity.name, "ACME STUDIO DOO");
    assert_eq!(vault.save(&path(), &identity).unwrap(), Saved::Unchanged);
}

#[test]
fn hand_edits_survive_an_edit_in_the_app() {
    let (d, vault) = vault_with(
        r#"format_version = 4
name = "Acme Studio"
email = "old@example.com"   # billing inbox
favourite_colour = "teal"

[[payment_accounts]]
id = "eur"
currencies = ["EUR"]
fields = [{ label = "IBAN", value = "XX00 0000" }]
bank_note = "the old branch"
"#,
    );
    let mut identity: Identity = vault.load(&path()).unwrap().unwrap();
    identity.email = Some("billing@example.com".into());
    identity.display_name = Some("Acme".into());
    assert_eq!(vault.save(&path(), &identity).unwrap(), Saved::Written);
    let text = fs::read_to_string(d.path().join("identities/acme-studio/identity.toml")).unwrap();
    assert_eq!(
        text,
        r#"format_version = 4
name = "Acme Studio"
email = "billing@example.com"   # billing inbox
favourite_colour = "teal"
display_name = "Acme"

[[payment_accounts]]
id = "eur"
currencies = ["EUR"]
fields = [{ label = "IBAN", value = "XX00 0000" }]
bank_note = "the old branch"
"#
    );
}

#[test]
fn a_custom_field_set_to_false_is_not_printed() {
    let identity: Identity = toml::from_str(
        "name = \"A\"\n[[custom]]\nlabel = \"Note\"\nvalue = \"x\"\nshow_on_pdf = false\n",
    )
    .unwrap();
    assert_eq!(identity.custom[0].show_on_pdf, None);
}

#[test]
fn a_company_folder_must_be_a_plain_name() {
    assert_eq!(
        Identity::path("acme-studio").unwrap().as_str(),
        "identities/acme-studio/identity.toml"
    );
    assert!(Identity::path("../etc").is_err());
    assert!(Identity::path("Acme").is_err());
}
