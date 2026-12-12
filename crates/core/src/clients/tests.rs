use std::fs;

use super::*;
use crate::model::{Contacts, DueTerms, Numbering};
use crate::vault::FileVault;

struct Fixture {
    dir: tempfile::TempDir,
    vault: Vault,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("vault.toml"), "name = \"Invoices\"\n").unwrap(); // allow-direct-write
        let vault = Vault::new(FileVault::open(dir.path()).unwrap());
        Self { dir, vault }
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.dir.path().join(path)).unwrap()
    }
    fn exists(&self, path: &str) -> bool {
        self.dir.path().join(path).exists()
    }
    fn put(&self, path: &str, text: &str) {
        let full = self.dir.path().join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap(); // allow-direct-write
    }
    fn add(&self, client: Client) -> String {
        match save(&self.vault, None, client, None).unwrap() {
            SaveResult::Saved { slug, .. } => slug,
            other => panic!("{other:?}"),
        }
    }
    fn trashed(&self) -> Vec<String> {
        let mut out = Vec::new();
        for stamp in fs::read_dir(self.dir.path().join(".duly/trash"))
            .into_iter()
            .flatten()
        {
            let root = stamp.unwrap().path();
            for e in fs::read_dir(root.join("clients")).into_iter().flatten() {
                out.push(e.unwrap().file_name().to_string_lossy().into_owned());
            }
        }
        out
    }
}

fn named(name: &str) -> Client {
    Client {
        name: name.into(),
        ..Default::default()
    }
}

// scenario: CLIENT-02
#[test]
fn adding_a_client_needs_only_a_name() {
    let f = Fixture::new();
    let slug = f.add(named("  Example Technologies Ltd "));
    assert_eq!(slug, "example-technologies-ltd");
    assert_eq!(
        f.read("clients/example-technologies-ltd.toml"),
        "format_version = 4\nname = \"Example Technologies Ltd\"\n"
    );
    let cards = list(&f.vault).unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].name, "Example Technologies Ltd");
}

#[test]
fn a_client_without_a_name_is_refused_and_nothing_is_written() {
    let f = Fixture::new();
    assert!(save(&f.vault, None, named("   "), None).is_err());
    assert!(!f.exists("clients"));
}

// scenario: CLIENT-03
#[test]
fn two_clients_with_the_same_name_get_their_own_files() {
    let f = Fixture::new();
    assert_eq!(f.add(named("Example Ltd")), "example-ltd");
    let first = f.read("clients/example-ltd.toml");
    assert_eq!(f.add(named("Example Ltd")), "example-ltd-2");
    assert_eq!(f.read("clients/example-ltd.toml"), first);
    // A hand-made file with capitals counts as taken too.
    f.put("clients/Other.toml", "name = \"x\"\n");
    assert_eq!(f.add(named("other")), "other-2");
}

#[test]
fn a_name_without_letters_still_gets_a_file_name() {
    let f = Fixture::new();
    assert_eq!(f.add(named("Рачуни")), "rachuni");
    assert_eq!(f.add(named("!!!")), "client");
}

// scenario: CLIENT-04
#[test]
fn renaming_keeps_the_file_name() {
    let f = Fixture::new();
    let slug = f.add(named("Example Ltd"));
    let opened = load(&f.vault, &slug).unwrap();
    let mut client = opened.client;
    client.name = "Example Group".into();
    let r = save(&f.vault, Some(&slug), client, Some(&opened.revision)).unwrap();
    assert!(matches!(r, SaveResult::Saved { ref slug, .. } if slug == "example-ltd"));
    assert!(
        f.read("clients/example-ltd.toml")
            .contains("name = \"Example Group\"")
    );
    assert_eq!(list(&f.vault).unwrap().len(), 1);
}

// scenario: CLIENT-07
#[test]
fn contacts_are_written_without_empty_lists() {
    let f = Fixture::new();
    let mut client = named("Example");
    client.contacts = Some(Contacts {
        to: vec![" accounts@example.com ".into(), "".into()],
        cc: vec!["pm@example.com".into()],
        ..Default::default()
    });
    let slug = f.add(client);
    let text = f.read(&format!("clients/{slug}.toml"));
    assert!(
        text.contains("[contacts]\nto = [\"accounts@example.com\"]\ncc = [\"pm@example.com\"]\n")
    );
    assert!(!text.contains("bcc"));

    // No addresses at all: no `[contacts]` table.
    let mut client = load(&f.vault, &slug).unwrap().client;
    client.contacts = Some(Contacts::default());
    save(&f.vault, Some(&slug), client, None).unwrap();
    assert!(!f.read(&format!("clients/{slug}.toml")).contains("contacts"));
}

// scenario: CLIENT-08
#[test]
fn settings_that_differ_are_written_only_when_filled_in() {
    let f = Fixture::new();
    let mut client = named("Example");
    client.terms = Some(DueTerms {
        kind: "net".into(),
        days: Some(30),
        extra: Default::default(),
    });
    client.numbering = Some(Numbering {
        scope: Some("client".into()),
        prefix: Some("EX".into()),
        ..Default::default()
    });
    let slug = f.add(client);
    let text = f.read(&format!("clients/{slug}.toml"));
    assert!(text.contains("[numbering]\nprefix = \"EX\"\nscope = \"client\"\n"));
    assert!(text.contains("[terms]\ntype = \"net\"\ndays = 30\n"));

    let mut client = load(&f.vault, &slug).unwrap().client;
    client.terms = None;
    client.numbering = None;
    save(&f.vault, Some(&slug), client, None).unwrap();
    assert_eq!(
        f.read(&format!("clients/{slug}.toml")),
        "format_version = 4\nname = \"Example\"\n"
    );
}

#[test]
fn the_form_gets_each_companys_defaults() {
    let f = Fixture::new();
    f.put(
        "vault.toml",
        "default_identity = \"acme\"\n[terms]\ntype = \"net\"\ndays = 14\n",
    );
    f.put(
        "identities/acme/identity.toml",
        "name = \"Acme\"\ncountry = \"RS\"\ndefault_currency = \"EUR\"\n[terms]\ntype = \"net\"\ndays = 21\n[numbering]\nscope = \"client\"\n",
    );
    f.put("identities/beta/identity.toml", "name = \"Beta\"\n");
    f.put("identities/broken/identity.toml", "name = \n");
    let o = options(&f.vault).unwrap();
    assert_eq!(o.default_company.as_deref(), Some("acme"));
    assert_eq!(
        o.companies,
        [
            CompanyChoice {
                slug: "acme".into(),
                name: "Acme".into(),
                country: Some("RS".into()),
                currency: Some("EUR".into()),
                terms_days: Some(21),
                per_client: true,
            },
            CompanyChoice {
                slug: "beta".into(),
                name: "Beta".into(),
                country: None,
                currency: None,
                terms_days: Some(14),
                per_client: false,
            },
        ]
    );
}

// scenario: CLIENT-10
#[test]
fn keys_of_later_features_and_comments_are_kept() {
    let f = Fixture::new();
    let original = r#"format_version = 4
name = "Example"   # as on their contract
tax = "rs-services-abroad"
language = "en"

[pdf]
template = "default"

[email]
template = "example-weekly"
"#;
    f.put("clients/example.toml", original);
    let opened = load(&f.vault, "example").unwrap();
    let mut client = opened.client;
    client.name = "Example Ltd".into();
    save(&f.vault, Some("example"), client, Some(&opened.revision)).unwrap();
    assert_eq!(
        f.read("clients/example.toml"),
        original.replace("\"Example\"", "\"Example Ltd\"")
    );
}

#[test]
fn a_file_changed_since_opening_is_not_overwritten() {
    let f = Fixture::new();
    let slug = f.add(named("Example"));
    let opened = load(&f.vault, &slug).unwrap();
    f.put("clients/example.toml", "name = \"Changed elsewhere\"\n");
    let r = save(
        &f.vault,
        Some(&slug),
        opened.client.clone(),
        Some(&opened.revision),
    );
    assert_eq!(r.unwrap(), SaveResult::ChangedOnDisk);
    assert_eq!(
        f.read("clients/example.toml"),
        "name = \"Changed elsewhere\"\n"
    );
    // Overwrite: the user chose to.
    save(&f.vault, Some(&slug), opened.client, None).unwrap();
    assert!(
        f.read("clients/example.toml")
            .contains("name = \"Example\"")
    );
}

#[test]
fn new_custom_fields_get_a_key_and_old_keys_stay() {
    let f = Fixture::new();
    let mut client = named("Example");
    client.custom = vec![crate::model::CustomField {
        label: "PO number".into(),
        value: "PO-1".into(),
        ..Default::default()
    }];
    let slug = f.add(client);
    let mut client = load(&f.vault, &slug).unwrap().client;
    assert_eq!(client.custom[0].key.as_deref(), Some("po_number"));
    client.custom[0].label = "Order".into();
    save(&f.vault, Some(&slug), client, None).unwrap();
    assert_eq!(
        load(&f.vault, &slug).unwrap().client.custom[0]
            .key
            .as_deref(),
        Some("po_number")
    );
}

// scenario: CLIENT-11
#[test]
fn deleting_a_client_moves_its_file_to_the_trash() {
    let f = Fixture::new();
    let slug = f.add(named("Example"));
    f.put(
        "invoices/acme/2026/a-1.toml",
        "client = \"someone-else\"\nnumber = \"A-1\"\n",
    );
    assert_eq!(
        delete(&f.vault, &slug).unwrap(),
        ClientDeleteResult::Deleted
    );
    assert!(!f.exists("clients/example.toml"));
    assert_eq!(f.trashed(), ["example.toml"]);
    assert!(list(&f.vault).unwrap().is_empty());
}

// scenario: CLIENT-12
#[test]
fn a_client_with_invoices_is_not_deleted() {
    let f = Fixture::new();
    let slug = f.add(named("Example"));
    f.put("invoices/acme/2026/a-1.toml", "client = \"example\"\n");
    f.put("invoices/acme/2026/a-2.toml", "client = \"example\"\n");
    // Unreadable, but it mentions the client: counted.
    f.put("invoices/beta/2026/b-1.toml", "client = \"example\n");
    assert_eq!(
        delete(&f.vault, &slug).unwrap(),
        ClientDeleteResult::InUse {
            invoices: 3,
            others: vec![]
        }
    );
    assert!(f.exists("clients/example.toml"));
}

#[test]
fn schedules_and_service_rates_naming_the_client_also_stop_a_delete() {
    let f = Fixture::new();
    let slug = f.add(named("Example"));
    f.put("schedules/weekly.toml", "client = \"example\"\n");
    f.put(
        "services/dev.toml",
        "name = \"Dev\"\n[[client_rates]]\nclient = \"example\"\nrate = 1\n",
    );
    f.put(
        "services/other.toml",
        "name = \"Other\"\nclient_rates = [{ client = \"x\" }]\n",
    );
    assert_eq!(
        delete(&f.vault, &slug).unwrap(),
        ClientDeleteResult::InUse {
            invoices: 0,
            others: vec!["schedules/weekly.toml".into(), "services/dev.toml".into()]
        }
    );
}

#[test]
fn repeated_tags_and_addresses_are_written_once() {
    let f = Fixture::new();
    let mut client = named("Example");
    client.tags = vec!["eu".into(), "eu".into()];
    client.contacts = Some(Contacts {
        to: vec!["a@x.com".into(), "a@x.com".into()],
        ..Default::default()
    });
    let slug = f.add(client);
    let c = load(&f.vault, &slug).unwrap().client;
    assert_eq!(c.tags, ["eu"]);
    assert_eq!(c.contacts.unwrap().to, ["a@x.com"]);
}

// scenario: CLIENT-13
#[test]
fn a_broken_file_is_listed_with_its_problem_and_left_alone() {
    let f = Fixture::new();
    f.add(named("Good"));
    let broken = "name = \"Broken\"\ncountry = \n";
    f.put("clients/broken.toml", broken);
    f.put("clients/Bad Name.toml", "name = \"x\"\n");
    f.put("clients/notes.txt", "not a client");
    let cards = list(&f.vault).unwrap();
    let names: Vec<_> = cards.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Bad Name", "broken", "Good"]);
    let p = cards[1].problem.as_ref().unwrap();
    assert_eq!(p.path, "clients/broken.toml");
    assert_eq!(p.line, Some(2));
    assert!(cards[0].problem.is_some());
    assert!(cards[2].problem.is_none());
    assert_eq!(f.read("clients/broken.toml"), broken);
    assert!(save(&f.vault, Some("broken"), named("Fixed"), None).is_err());
    assert_eq!(f.read("clients/broken.toml"), broken);
}

#[test]
fn the_list_carries_country_currency_and_tags() {
    let f = Fixture::new();
    f.put(
        "clients/example.toml",
        "name = \"Example\"\ncountry = \"GB\"\ncurrency = \"EUR\"\ntags = [\"retainer\"]\n",
    );
    let card = &list(&f.vault).unwrap()[0];
    assert_eq!(card.country.as_deref(), Some("GB"));
    assert_eq!(card.currency.as_deref(), Some("EUR"));
    assert_eq!(card.tags, ["retainer"]);
}

#[test]
fn a_card_without_a_currency_shows_the_billing_companys() {
    let f = Fixture::new();
    f.put("vault.toml", "default_identity = \"acme\"\n");
    f.put(
        "identities/acme/identity.toml",
        "name = \"Acme\"\ndefault_currency = \"EUR\"\n",
    );
    f.put(
        "identities/beta/identity.toml",
        "name = \"Beta\"\ndefault_currency = \"USD\"\n",
    );
    f.put("clients/a.toml", "name = \"A\"\n");
    f.put("clients/b.toml", "name = \"B\"\nidentity = \"beta\"\n");
    f.put(
        "clients/c.toml",
        "name = \"C\"\nidentity = \"beta\"\ncurrency = \"GBP\"\n",
    );
    let currencies: Vec<_> = list(&f.vault)
        .unwrap()
        .into_iter()
        .map(|c| c.currency.unwrap_or_default())
        .collect();
    assert_eq!(currencies, ["EUR", "USD", "GBP"]);
}
