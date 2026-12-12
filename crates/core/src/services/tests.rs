use std::fs;

use super::*;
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
    fn put(&self, path: &str, text: &str) {
        let full = self.dir.path().join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap(); // allow-direct-write
    }
    fn sample(&self, name: &str) {
        let text = fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/vaults/v4-sample")
                .join(name),
        )
        .unwrap();
        self.put(name, &text);
    }
    fn revision(&self) -> String {
        list(&self.vault).unwrap().revision
    }
    fn add(&self, name: &str) -> String {
        let service = Service {
            name: name.into(),
            ..Default::default()
        };
        match save(&self.vault, None, service, vec![], &self.revision()).unwrap() {
            SaveResult::Saved { slug, .. } => slug,
            other => panic!("{other:?}"),
        }
    }
}

fn price(client: &str, rate: i64) -> ClientRate {
    ClientRate {
        client: client.into(),
        rate: Some(rate),
        currency: Some("EUR".into()),
        ..Default::default()
    }
}

// scenario: SERVICE-01
#[test]
fn without_a_file_the_list_is_empty() {
    let f = Fixture::new();
    let cards = list(&f.vault).unwrap();
    assert!(cards.cards.is_empty());
    assert_eq!(cards.revision, "none");
}

// scenario: SERVICE-02
#[test]
fn adding_a_service_needs_only_a_name() {
    let f = Fixture::new();
    assert_eq!(f.add("  Software Development "), "software-development");
    let text = f.read("services.toml");
    assert_eq!(
        text,
        "format_version = 4\n\n[[services]]\nslug = \"software-development\"\nname = \"Software Development\"\n"
    );
    assert_eq!(
        list(&f.vault).unwrap().cards[0].name,
        "Software Development"
    );

    let empty = Service::default();
    assert!(save(&f.vault, None, empty, vec![], &f.revision()).is_err());
}

// scenario: SERVICE-03
#[test]
fn two_services_with_the_same_name_get_their_own_ids() {
    let f = Fixture::new();
    assert_eq!(f.add("Consulting"), "consulting");
    assert_eq!(f.add("Consulting"), "consulting-2");
    let file = load(&f.vault, "consulting").unwrap();
    assert_eq!(file.service.name, "Consulting");
}

// scenario: SERVICE-04
#[test]
fn renaming_keeps_the_id() {
    let f = Fixture::new();
    f.add("Consulting");
    let mut file = load(&f.vault, "consulting").unwrap();
    file.service.name = "Advice".into();
    save(
        &f.vault,
        Some("consulting"),
        file.service,
        file.prices,
        &file.revision,
    )
    .unwrap();
    let file = load(&f.vault, "consulting").unwrap();
    assert_eq!(
        (file.slug.as_str(), file.service.name.as_str()),
        ("consulting", "Advice")
    );
}

// scenario: SERVICE-05
#[test]
fn saving_one_service_leaves_the_others_alone() {
    let f = Fixture::new();
    f.sample("services.toml");
    let before = f.read("services.toml");
    let mut file = load(&f.vault, "product-development").unwrap();
    file.service.rate = Some(500000);
    save(
        &f.vault,
        Some("product-development"),
        file.service,
        vec![price("example-tech", 450000)],
        &file.revision,
    )
    .unwrap();
    let after = f.read("services.toml");
    // Everything before the edited service is byte for byte the same.
    let edited = before.find("slug = \"product-development\"").unwrap();
    assert_eq!(after[..edited], before[..edited]);
    assert!(after.contains("internal_ref = \"SD-1\""));
    assert!(after.contains("rate = 500000"));
    // The other service's price stays first; the new one follows.
    let rates: Vec<(String, String)> = toml::from_str::<ServiceList>(&after)
        .unwrap()
        .client_rates
        .into_iter()
        .map(|r| (r.client, r.service))
        .collect();
    assert_eq!(
        rates,
        [
            ("example-tech".into(), "software-development".into()),
            ("example-tech".into(), "product-development".into())
        ]
    );
}

// scenario: SERVICE-05
#[test]
fn a_comment_stays_with_its_client_price() {
    let f = Fixture::new();
    f.put(
        "services.toml",
        "format_version = 4\n\n[[services]]\nslug = \"dev\"\nname = \"Dev\"\n\n\
         # price for a\n[[client_rates]]\nclient = \"a\"\nservice = \"dev\"\nrate = 100\n\n\
         # price for b\n[[client_rates]]\nclient = \"b\"\nservice = \"dev\"\nrate = 200\n",
    );
    let file = load(&f.vault, "dev").unwrap();
    // Remove a's price, change b's.
    save(
        &f.vault,
        Some("dev"),
        file.service,
        vec![price("b", 250)],
        &file.revision,
    )
    .unwrap();
    let after = f.read("services.toml");
    assert!(!after.contains("# price for a"), "{after}");
    assert!(
        after.contains("# price for b\n[[client_rates]]\nclient = \"b\""),
        "{after}"
    );
}

// scenario: SERVICE-05
#[test]
fn a_change_on_disk_since_opening_is_not_overwritten() {
    let f = Fixture::new();
    f.sample("services.toml");
    let file = load(&f.vault, "product-development").unwrap();
    f.put(
        "services.toml",
        &format!("{}\n# edited elsewhere\n", f.read("services.toml")),
    );
    assert_eq!(
        save(
            &f.vault,
            Some("product-development"),
            file.service,
            file.prices,
            &file.revision
        )
        .unwrap(),
        SaveResult::ChangedOnDisk
    );
    assert!(f.read("services.toml").contains("# edited elsewhere"));
}

// scenario: SERVICE-06
#[test]
fn a_clients_own_price_is_added_and_removed_on_the_service() {
    let f = Fixture::new();
    let slug = f.add("Software Development");
    let file = load(&f.vault, &slug).unwrap();
    // Empty rows and a second price for the same client are left out.
    let prices = vec![price("acme", 25000), price("  ", 1), price("acme", 1)];
    save(&f.vault, Some(&slug), file.service, prices, &file.revision).unwrap();
    let text = f.read("services.toml");
    assert!(
        text.contains(
            "[[client_rates]]\nclient = \"acme\"\nservice = \"software-development\"\nrate = 25000\ncurrency = \"EUR\"\n"
        ),
        "{text}"
    );
    assert_eq!(list(&f.vault).unwrap().cards[0].client_prices, 1);

    let file = load(&f.vault, &slug).unwrap();
    assert_eq!(file.prices.len(), 1);
    save(&f.vault, Some(&slug), file.service, vec![], &file.revision).unwrap();
    assert!(!f.read("services.toml").contains("client_rates"));
}

// scenario: SERVICE-08
#[test]
fn deleting_removes_the_service_and_its_prices_unless_a_schedule_uses_it() {
    let f = Fixture::new();
    f.sample("services.toml");
    f.put(
        "schedules/example.toml",
        "client = \"example-tech\"\n[[lines]]\nservice = \"software-development\"\n",
    );
    let rev = f.revision();
    assert_eq!(
        delete(&f.vault, "software-development", &rev).unwrap(),
        ServiceDeleteResult::InUse {
            schedules: vec!["schedules/example.toml".into()]
        }
    );
    assert!(f.read("services.toml").contains("software-development"));

    f.put("schedules/example.toml", "client = \"example-tech\"\n");
    assert_eq!(
        delete(&f.vault, "software-development", &rev).unwrap(),
        ServiceDeleteResult::Deleted
    );
    let text = f.read("services.toml");
    assert!(!text.contains("software-development"), "{text}");
    assert!(!text.contains("client_rates"));
    assert!(text.contains("product-development"));
    assert!(text.contains("# Fictional sample price list"));

    assert_eq!(
        delete(&f.vault, "product-development", &rev).unwrap(),
        ServiceDeleteResult::ChangedOnDisk
    );
}

// scenario: SERVICE-09
#[test]
fn a_line_gets_the_services_defaults_and_the_clients_own_price() {
    let f = Fixture::new();
    f.sample("services.toml");
    f.sample("tax.toml");
    f.put(
        "vault.toml",
        "name = \"Invoices\"\ndefault_identity = \"acme-studio\"\n",
    );
    f.put("identities/acme-studio/identity.toml", "name = \"Acme\"\n");
    f.put(
        "clients/example-tech.toml",
        "name = \"Example\"\ncountry = \"GB\"\n",
    );
    f.put(
        "clients/domestic.toml",
        "name = \"Domestic\"\ncountry = \"RS\"\n",
    );

    let own = line_defaults(&f.vault, "software-development", Some("example-tech")).unwrap();
    assert_eq!(
        own,
        LineDefaults {
            description: "Software Development Services ({{period.start}} - {{period.end}})".into(),
            unit: Some("week".into()),
            rate: Some(25000),
            currency: Some("EUR".into()),
            tax: Some("rs-services-abroad".into()),
        }
    );
    let other = line_defaults(&f.vault, "software-development", Some("domestic")).unwrap();
    assert_eq!(other.rate, Some(30000));
    assert_eq!(other.tax.as_deref(), Some("rs-standard"));

    // A company that isn't VAT-registered names its code: every client gets it.
    f.put(
        "identities/acme-studio/identity.toml",
        "name = \"Acme\"\ntax = \"rs-not-vat-registered\"\n",
    );
    let unregistered = line_defaults(&f.vault, "software-development", Some("domestic")).unwrap();
    assert_eq!(unregistered.tax.as_deref(), Some("rs-not-vat-registered"));

    // A client price in another currency with no rate: the service's rate isn't relabelled.
    let text = f.read("services.toml").replace(
        "client = \"example-tech\"\nservice = \"software-development\"\nrate = 25000\ncurrency = \"EUR\"",
        "client = \"example-tech\"\nservice = \"software-development\"\ncurrency = \"USD\"",
    );
    assert!(text.contains("currency = \"USD\""));
    f.put("services.toml", &text);
    let usd = line_defaults(&f.vault, "software-development", Some("example-tech")).unwrap();
    assert_eq!((usd.rate, usd.currency.as_deref()), (None, Some("USD")));

    // A rate without any currency means no amount: it's typed on the line.
    f.put(
        "services.toml",
        "[[services]]\nslug = \"bare\"\nname = \"Bare\"\nrate = 300\n",
    );
    assert_eq!(line_defaults(&f.vault, "bare", None).unwrap().rate, None);
    f.sample("services.toml");

    // No line text: the name. No client: the service's price, the default code.
    let fixed = line_defaults(&f.vault, "product-development", None).unwrap();
    assert_eq!(fixed.description, "Product Development Services");
    assert_eq!(fixed.rate, None);
    assert_eq!(fixed.tax.as_deref(), Some("rs-not-vat-registered"));
}

// scenario: SERVICE-10
#[test]
fn a_clients_prices_are_listed_for_the_client() {
    let f = Fixture::new();
    f.sample("services.toml");
    let prices = client_prices(&f.vault, "example-tech").unwrap();
    assert_eq!(
        prices,
        [ClientPrice {
            service: "software-development".into(),
            service_name: "Software Development Services".into(),
            unit: Some("week".into()),
            rate: Some(25000),
            currency: Some("EUR".into()),
        }]
    );
    assert!(client_prices(&f.vault, "nobody").unwrap().is_empty());
}

// scenario: SERVICE-11
#[test]
fn a_file_that_cant_be_read_is_never_written() {
    let f = Fixture::new();
    f.put("services.toml", "[[services]\nslug = ");
    assert!(list(&f.vault).is_err());
    let service = Service {
        name: "New".into(),
        ..Default::default()
    };
    assert!(save(&f.vault, None, service, vec![], "none").is_err());
    assert_eq!(f.read("services.toml"), "[[services]\nslug = ");
}
