use std::fs;

use super::*;
use crate::model::{Identity, Labeled};
use crate::vault::FileVault;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n0000";
const JPG: &[u8] = b"\xff\xd8\xff\xe00000";
const SVG: &[u8] = b"<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>\n";

struct Fixture {
    dir: tempfile::TempDir,
    /// Files outside the vault (picked images): one folder per test, so parallel tests never
    /// overwrite each other's (`../outside/` in the temp root was shared).
    outside: tempfile::TempDir,
    vault: Vault,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("vault.toml"), "name = \"Invoices\"\n").unwrap(); // allow-direct-write
        let vault = Vault::new(FileVault::open(dir.path()).unwrap());
        Self {
            dir,
            outside: tempfile::tempdir().unwrap(),
            vault,
        }
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.dir.path().join(path)).unwrap()
    }
    fn exists(&self, path: &str) -> bool {
        self.dir.path().join(path).exists()
    }
    fn put(&self, path: &str, bytes: &[u8]) -> String {
        let full = match path.strip_prefix("../outside/") {
            Some(name) => self.outside.path().join(name),
            None => self.dir.path().join(path),
        };
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(&full, bytes).unwrap(); // allow-direct-write
        full.to_string_lossy().into_owned()
    }
    /// Files in the trash, as `<path inside the vault>`, sorted.
    fn trashed(&self) -> Vec<String> {
        let mut out = Vec::new();
        let trash = self.dir.path().join(".duly/trash");
        for stamp in fs::read_dir(&trash).into_iter().flatten() {
            let root = stamp.unwrap().path();
            collect(&root, &root, &mut out);
        }
        out.sort();
        out
    }
    fn add(&self, name: &str) -> String {
        match save(
            &self.vault,
            None,
            named(name),
            None,
            &ImageChanges::default(),
        )
        .unwrap()
        {
            SaveResult::Saved { slug, .. } => slug,
            other => panic!("{other:?}"),
        }
    }
    fn default(&self) -> Option<String> {
        let s: VaultSettings = self.vault.load(&VaultSettings::path()).unwrap().unwrap();
        s.default_identity
    }
}

fn collect(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<String>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            collect(root, &p, out);
        } else {
            out.push(p.strip_prefix(root).unwrap().to_string_lossy().into_owned());
        }
    }
}

fn named(name: &str) -> Identity {
    Identity {
        name: name.into(),
        ..Identity::default()
    }
}

fn replace(source: &str) -> ImageChange {
    ImageChange::Replace {
        source: source.into(),
    }
}

fn saved_revision(r: SaveResult) -> String {
    match r {
        SaveResult::Saved { revision, .. } => revision,
        other => panic!("{other:?}"),
    }
}

// scenario: COMP-02
#[test]
fn a_new_company_needs_only_a_name() {
    let f = Fixture::new();
    assert_eq!(f.add("Acme Studio"), "acme-studio");
    assert_eq!(
        f.read("identities/acme-studio/identity.toml"),
        "format_version = 5\nname = \"Acme Studio\"\n"
    );
    let cards = list(&f.vault).unwrap();
    assert_eq!(
        cards,
        vec![CompanyCard {
            slug: "acme-studio".into(),
            name: "Acme Studio".into(),
            display_name: None,
            is_default: true,
            problem: None,
        }]
    );
}

#[test]
fn a_name_of_only_spaces_is_refused_and_nothing_is_written() {
    let f = Fixture::new();
    let err = save(&f.vault, None, named("   "), None, &ImageChanges::default()).unwrap_err();
    assert!(matches!(err, VaultError::Invalid { .. }), "{err:?}");
    assert!(!f.exists("identities"));
}

#[test]
fn folder_names_are_plain_ascii() {
    assert_eq!(
        slug_for("Računi Đorđević d.o.o.", &[]),
        "racuni-dordevic-d-o-o"
    );
    assert_eq!(slug_for("  Straße & Söhne  ", &[]), "strasse-sohne");
    // Generic transliteration: Cyrillic ч reads "ch". Only the folder name; the name is kept.
    assert_eq!(slug_for("Рачуни", &[]), "rachuni");
    assert_eq!(slug_for("!!!", &[]), "company");
    assert_eq!(slug_for(&"a".repeat(200), &[]).len(), 60);
}

// scenario: COMP-04
#[test]
fn the_same_name_twice_gets_its_own_folder() {
    let f = Fixture::new();
    f.add("Acme Studio");
    let first = f.read("identities/acme-studio/identity.toml");
    assert_eq!(f.add("Acme Studio"), "acme-studio-2");
    assert_eq!(f.add("ACME studio"), "acme-studio-3");
    assert_eq!(f.read("identities/acme-studio/identity.toml"), first);
}

// scenario: COMP-05
#[test]
fn renaming_keeps_the_folder() {
    let f = Fixture::new();
    let slug = f.add("Acme Studio");
    let opened = load(&f.vault, &slug).unwrap();
    let r = save(
        &f.vault,
        Some(&slug),
        named("Acme Design"),
        Some(&opened.revision),
        &ImageChanges::default(),
    )
    .unwrap();
    assert!(matches!(r, SaveResult::Saved { ref slug, .. } if slug == "acme-studio"));
    assert_eq!(
        f.read("identities/acme-studio/identity.toml"),
        "format_version = 5\nname = \"Acme Design\"\n"
    );
    assert!(!f.exists("identities/acme-design"));
}

// scenario: COMP-06
#[test]
fn the_first_company_becomes_the_default() {
    let f = Fixture::new();
    f.add("Zeta");
    f.add("Alpha");
    assert_eq!(f.default().as_deref(), Some("zeta"));
    assert_eq!(
        f.read("vault.toml"),
        "format_version = 5\nname = \"Invoices\"\ndefault_identity = \"zeta\"\n"
    );
    let cards = list(&f.vault).unwrap();
    let names: Vec<(&str, bool)> = cards
        .iter()
        .map(|c| (c.name.as_str(), c.is_default))
        .collect();
    assert_eq!(names, [("Alpha", false), ("Zeta", true)]);
}

#[test]
fn a_default_pointing_at_a_missing_folder_is_taken_over() {
    let f = Fixture::new();
    f.put(
        "vault.toml",
        b"name = \"Invoices\"\ndefault_identity = \"gone\"\n",
    );
    f.add("Acme");
    assert_eq!(f.default().as_deref(), Some("acme"));
}

// scenario: COMP-07
#[test]
fn another_company_can_be_made_the_default() {
    let f = Fixture::new();
    f.add("Alpha");
    f.add("Beta");
    make_default(&f.vault, "beta").unwrap();
    assert_eq!(f.default().as_deref(), Some("beta"));
    assert!(make_default(&f.vault, "nobody").is_err());
    assert_eq!(f.default().as_deref(), Some("beta"));
}

// scenario: COMP-19
#[test]
fn a_broken_file_is_listed_with_its_problem_and_never_written() {
    let f = Fixture::new();
    f.add("Alpha");
    let broken = "name = \"Broken\n";
    f.put("identities/broken/identity.toml", broken.as_bytes());
    let cards = list(&f.vault).unwrap();
    assert_eq!(cards.len(), 2);
    let card = cards.iter().find(|c| c.slug == "broken").unwrap();
    assert_eq!(card.name, "broken");
    let problem = card.problem.as_ref().unwrap();
    assert_eq!(problem.path, "identities/broken/identity.toml");
    assert_eq!(problem.line, Some(1));
    assert!(load(&f.vault, "broken").is_err());
    assert!(
        save(
            &f.vault,
            Some("broken"),
            named("Fixed"),
            None,
            &ImageChanges::default()
        )
        .is_err()
    );
    assert_eq!(f.read("identities/broken/identity.toml"), broken);
}

#[test]
fn folders_without_a_company_file_are_not_companies() {
    let f = Fixture::new();
    f.put("identities/notes/readme.txt", b"hi");
    assert_eq!(list(&f.vault).unwrap(), vec![]);
}

// scenario: COMP-20
#[test]
fn a_file_changed_since_opening_is_not_overwritten_unless_asked() {
    let f = Fixture::new();
    let slug = f.add("Acme");
    let opened = load(&f.vault, &slug).unwrap();
    let elsewhere = "format_version = 5\nname = \"Acme (edited on the laptop)\"\n";
    f.put("identities/acme/identity.toml", elsewhere.as_bytes());

    let r = save(
        &f.vault,
        Some(&slug),
        named("Acme here"),
        Some(&opened.revision),
        &ImageChanges::default(),
    );
    assert_eq!(r.unwrap(), SaveResult::ChangedOnDisk);
    assert_eq!(f.read("identities/acme/identity.toml"), elsewhere);

    // Overwrite: the user chose it.
    save(
        &f.vault,
        Some(&slug),
        named("Acme here"),
        None,
        &ImageChanges::default(),
    )
    .unwrap();
    assert_eq!(
        f.read("identities/acme/identity.toml"),
        "format_version = 5\nname = \"Acme here\"\n"
    );
}

#[test]
fn the_revision_after_saving_lets_the_next_save_through() {
    let f = Fixture::new();
    let slug = f.add("Acme");
    let rev = load(&f.vault, &slug).unwrap().revision;
    let rev = saved_revision(
        save(
            &f.vault,
            Some(&slug),
            named("A"),
            Some(&rev),
            &ImageChanges::default(),
        )
        .unwrap(),
    );
    assert_eq!(rev, load(&f.vault, &slug).unwrap().revision);
    saved_revision(
        save(
            &f.vault,
            Some(&slug),
            named("B"),
            Some(&rev),
            &ImageChanges::default(),
        )
        .unwrap(),
    );
}

#[test]
fn a_company_deleted_elsewhere_counts_as_changed() {
    let f = Fixture::new();
    let slug = f.add("Acme");
    let rev = load(&f.vault, &slug).unwrap().revision;
    fs::remove_file(f.dir.path().join("identities/acme/identity.toml")).unwrap();
    let r = save(
        &f.vault,
        Some(&slug),
        named("Acme"),
        Some(&rev),
        &ImageChanges::default(),
    );
    assert_eq!(r.unwrap(), SaveResult::ChangedOnDisk);
}

// scenario: COMP-10
#[test]
fn a_logo_is_copied_into_the_company_folder() {
    let f = Fixture::new();
    let source = f.put("../outside/My Logo.png", PNG);
    let images = ImageChanges {
        logo: replace(&source),
        ..Default::default()
    };
    let r = save(&f.vault, None, named("Acme"), None, &images).unwrap();
    assert!(matches!(r, SaveResult::Saved { .. }));
    assert_eq!(
        fs::read(f.dir.path().join("identities/acme/logo.png")).unwrap(),
        PNG
    );
    assert_eq!(
        f.read("identities/acme/identity.toml"),
        "format_version = 5\nname = \"Acme\"\nlogo = \"logo.png\"\n"
    );
    assert_eq!(fs::read(&source).unwrap(), PNG);
}

#[test]
fn only_png_jpg_and_svg_are_accepted_whatever_the_extension() {
    let f = Fixture::new();
    let slug = f.add("Acme");
    let pdf = f.put("../outside/logo.png", b"%PDF-1.7 not an image");
    let images = ImageChanges {
        logo: replace(&pdf),
        ..Default::default()
    };
    let before = f.read("identities/acme/identity.toml");
    let err = save(&f.vault, Some(&slug), named("Acme 2"), None, &images).unwrap_err();
    assert!(err.to_string().contains("PNG, JPG or SVG"), "{err}");
    assert_eq!(f.read("identities/acme/identity.toml"), before);

    let jpg = f.put("../outside/photo.jpeg", JPG);
    let images = ImageChanges {
        logo: replace(&jpg),
        ..Default::default()
    };
    save(&f.vault, Some(&slug), named("Acme"), None, &images).unwrap();
    assert!(f.exists("identities/acme/logo.jpg"));
}

#[test]
fn a_huge_image_is_refused() {
    let f = Fixture::new();
    let mut big = PNG.to_vec();
    big.resize(MAX_IMAGE_BYTES + 1, 0);
    let source = f.put("../outside/big.png", &big);
    let images = ImageChanges {
        logo: replace(&source),
        ..Default::default()
    };
    let err = save(&f.vault, None, named("Acme"), None, &images).unwrap_err();
    assert!(err.to_string().contains("5 MB"), "{err}");
    assert!(!f.exists("identities"));
}

// scenario: COMP-11
#[test]
fn replacing_or_removing_the_logo_keeps_the_old_one_in_the_trash() {
    let f = Fixture::new();
    let png = f.put("../outside/a.png", PNG);
    let svg = f.put("../outside/b.svg", SVG);
    save(
        &f.vault,
        None,
        named("Acme"),
        None,
        &ImageChanges {
            logo: replace(&png),
            ..Default::default()
        },
    )
    .unwrap();

    let mut acme = load(&f.vault, "acme").unwrap().identity;
    save(
        &f.vault,
        Some("acme"),
        acme.clone(),
        None,
        &ImageChanges {
            logo: replace(&svg),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!f.exists("identities/acme/logo.png"));
    assert_eq!(
        fs::read(f.dir.path().join("identities/acme/logo.svg")).unwrap(),
        SVG
    );
    assert_eq!(f.trashed(), ["identities/acme/logo.png"]);

    acme = load(&f.vault, "acme").unwrap().identity;
    assert_eq!(acme.logo.as_deref(), Some("logo.svg"));
    save(
        &f.vault,
        Some("acme"),
        acme,
        None,
        &ImageChanges {
            logo: ImageChange::Remove,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        f.trashed(),
        ["identities/acme/logo.png", "identities/acme/logo.svg"]
    );
    assert_eq!(
        f.read("identities/acme/identity.toml"),
        "format_version = 5\nname = \"Acme\"\n"
    );
}

#[test]
fn replacing_with_the_same_file_name_keeps_the_old_copy_too() {
    let f = Fixture::new();
    let a = f.put("../outside/a.png", PNG);
    let b = f.put("../outside/b.png", b"\x89PNG\r\n\x1a\nnew!");
    save(
        &f.vault,
        None,
        named("Acme"),
        None,
        &ImageChanges {
            logo: replace(&a),
            ..Default::default()
        },
    )
    .unwrap();
    let acme = load(&f.vault, "acme").unwrap().identity;
    save(
        &f.vault,
        Some("acme"),
        acme,
        None,
        &ImageChanges {
            logo: replace(&b),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(f.trashed(), ["identities/acme/logo.png"]);
    assert_eq!(
        fs::read(f.dir.path().join("identities/acme/logo.png")).unwrap(),
        b"\x89PNG\r\n\x1a\nnew!"
    );
}

// scenario: COMP-12
#[test]
fn a_signature_can_be_an_image_text_or_both() {
    let f = Fixture::new();
    let png = f.put("../outside/sig.png", PNG);
    let mut acme = named("Acme");
    acme.signature_text = Some("Jane Doe\nAcme".into());
    save(
        &f.vault,
        None,
        acme,
        None,
        &ImageChanges {
            signature: replace(&png),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        f.read("identities/acme/identity.toml"),
        "format_version = 5\nname = \"Acme\"\nsignature = \"signature.png\"\nsignature_text = \"\"\"\nJane Doe\nAcme\"\"\"\n"
    );
}

// scenario: COMP-17
#[test]
fn a_company_in_use_is_not_deleted() {
    let f = Fixture::new();
    f.add("Acme");
    f.add("Beta");
    f.put(
        "clients/example.toml",
        b"name = \"Example Ltd\"\nidentity = \"beta\"\n",
    );
    f.put(
        "clients/other.toml",
        b"name = \"Other\"\nidentity = \"acme\"\n",
    );
    f.put("invoices/beta/2026/ex-1.toml", b"number = \"1\"\n");
    f.put("invoices/beta/2026/ex-2.toml", b"number = \"2\"\n");
    assert_eq!(
        delete(&f.vault, "beta").unwrap(),
        DeleteResult::InUse {
            clients: vec!["Example Ltd".into()],
            invoices: 2
        }
    );
    assert!(f.exists("identities/beta/identity.toml"));
}

#[test]
fn clients_without_a_company_use_the_default_one() {
    let f = Fixture::new();
    f.add("Acme");
    f.add("Beta");
    f.put("clients/plain.toml", b"name = \"Plain Client\"\n");
    assert_eq!(
        delete(&f.vault, "acme").unwrap(),
        DeleteResult::InUse {
            clients: vec!["Plain Client".into()],
            invoices: 0
        }
    );
    assert_eq!(delete(&f.vault, "beta").unwrap(), DeleteResult::Deleted);
}

// scenario: COMP-18
#[test]
fn deleting_the_default_moves_it_to_the_trash_and_passes_the_default_on() {
    let f = Fixture::new();
    f.add("Acme");
    f.add("Zeta");
    f.add("Beta");
    assert_eq!(delete(&f.vault, "acme").unwrap(), DeleteResult::Deleted);
    assert!(!f.exists("identities/acme"));
    assert_eq!(f.trashed(), ["identities/acme/identity.toml"]);
    assert_eq!(f.default().as_deref(), Some("beta"));

    delete(&f.vault, "beta").unwrap();
    delete(&f.vault, "zeta").unwrap();
    assert_eq!(f.default(), None);
    assert_eq!(
        f.read("vault.toml"),
        "format_version = 5\nname = \"Invoices\"\n"
    );
}

#[test]
fn hand_written_parts_of_the_file_survive_saving_from_the_form() {
    let f = Fixture::new();
    f.put(
        "identities/acme/identity.toml",
        b"# my company\nname = \"Acme\"\n\n[sending]\naccount = \"default\"\n",
    );
    let mut acme = load(&f.vault, "acme").unwrap().identity;
    acme.ids.push(Labeled {
        label: "PIB (tax ID)".into(),
        value: "100000000".into(),
        ..Default::default()
    });
    save(&f.vault, Some("acme"), acme, None, &ImageChanges::default()).unwrap();
    assert_eq!(
        f.read("identities/acme/identity.toml"),
        "# my company\nformat_version = 5\nname = \"Acme\"\nids = [\n  { label = \"PIB (tax ID)\", value = \"100000000\" },\n]\n\n[sending]\naccount = \"default\"\n"
    );
}

#[test]
fn images_show_in_the_form_as_data_urls() {
    let f = Fixture::new();
    let png = f.put("a.png", PNG);
    let svg = f.put("b.svg", SVG);
    assert_eq!(
        image_url(Path::new(&png)).unwrap(),
        "data:image/png;base64,iVBORw0KGgowMDAw"
    );
    assert!(
        image_url(Path::new(&svg))
            .unwrap()
            .starts_with("data:image/svg+xml;base64,")
    );
    assert!(image_url(Path::new(&f.put("c.txt", b"text"))).is_err());
}

#[test]
fn a_full_company_is_written_like_the_docs() {
    let f = Fixture::new();
    let label = |l: &str, v: &str| Labeled {
        label: l.into(),
        value: v.into(),
        ..Default::default()
    };
    let acme = Identity {
        name: "Acme Studio".into(),
        address: vec!["Example Street 1".into(), "11000 Belgrade".into()],
        ids: vec![label("PIB (tax ID)", "100000000")],
        numbering: Some(crate::model::Numbering {
            pattern: Some("{{identity.prefix}}-{{seq}}/{{year}}".into()),
            prefix: Some("AS".into()),
            reset: Some("yearly".into()),
            ..Default::default()
        }),
        payment_accounts: vec![crate::model::PaymentAccount {
            id: "eur".into(),
            currencies: vec!["EUR".into()],
            fields: vec![label("IBAN", "XX00 0000"), label("SWIFT", "EXAMXXBG")],
            ..Default::default()
        }],
        custom: vec![crate::model::CustomField {
            key: Some("vat_office".into()),
            label: "VAT office".into(),
            value: "Office 3".into(),
            show_on_pdf: Some("from".into()),
            ..Default::default()
        }],
        ..named("")
    };
    save(&f.vault, None, acme, None, &ImageChanges::default()).unwrap();
    assert_eq!(
        f.read("identities/acme-studio/identity.toml"),
        r#"format_version = 5
name = "Acme Studio"
address = ["Example Street 1", "11000 Belgrade"]
ids = [
  { label = "PIB (tax ID)", value = "100000000" },
]

[numbering]
pattern = "{{identity.prefix}}-{{seq}}/{{year}}"
prefix = "AS"
reset = "yearly"

[[payment_accounts]]
id = "eur"
currencies = ["EUR"]
fields = [
  { label = "IBAN", value = "XX00 0000" },
  { label = "SWIFT", value = "EXAMXXBG" },
]

[[custom]]
key = "vat_office"
label = "VAT office"
value = "Office 3"
show_on_pdf = "from"
"#
    );
}

// Review fixes (F005).

#[test]
fn adding_never_merges_into_an_existing_folder_whatever_its_case() {
    let f = Fixture::new();
    let hand = "name = \"Hand\"\n";
    f.put("identities/Acme/identity.toml", hand.as_bytes());
    assert_eq!(f.add("Acme"), "acme-2");
    assert_eq!(f.read("identities/Acme/identity.toml"), hand);
    assert_eq!(slug_for("Acme", &["ACME".into()]), "acme-2");
}

#[test]
fn a_folder_with_an_unusable_name_is_listed_as_a_problem() {
    let f = Fixture::new();
    f.add("Alpha");
    f.put("identities/My Co/identity.toml", b"name = \"My Co\"\n");
    let cards = list(&f.vault).unwrap();
    assert_eq!(cards.len(), 2);
    let odd = cards.iter().find(|c| c.slug == "My Co").unwrap();
    let problem = odd.problem.as_ref().unwrap();
    assert_eq!(problem.path, "identities/My Co");
    assert!(problem.message.contains("lowercase"), "{}", problem.message);
}

#[test]
fn adding_with_an_unreadable_vault_file_writes_nothing() {
    let f = Fixture::new();
    f.put("vault.toml", b"name = \"Invoices\n");
    assert!(
        save(
            &f.vault,
            None,
            named("Beta"),
            None,
            &ImageChanges::default()
        )
        .is_err()
    );
    assert!(!f.exists("identities"));
}

#[test]
fn a_client_file_that_cant_be_read_but_names_the_company_blocks_deleting_it() {
    let f = Fixture::new();
    f.add("Acme");
    f.add("Beta");
    f.put(
        "clients/broken.toml",
        b"name = \"Broken\nidentity = \"beta\"\n",
    );
    assert_eq!(
        delete(&f.vault, "beta").unwrap(),
        DeleteResult::InUse {
            clients: vec!["broken (file can't be read)".into()],
            invoices: 0
        }
    );
}

#[test]
fn deleting_with_an_unreadable_vault_file_is_refused() {
    let f = Fixture::new();
    f.add("Acme");
    f.put("vault.toml", b"name = \"Invoices\n");
    assert!(delete(&f.vault, "acme").is_err());
    assert!(f.exists("identities/acme/identity.toml"));
}

#[test]
fn a_stray_file_with_the_new_image_name_goes_to_the_trash_first() {
    let f = Fixture::new();
    f.add("Acme");
    f.put("identities/acme/logo.png", b"\x89PNG\r\n\x1a\nstray");
    let png = f.put("../outside/a.png", PNG);
    let acme = load(&f.vault, "acme").unwrap().identity;
    save(
        &f.vault,
        Some("acme"),
        acme,
        None,
        &ImageChanges {
            logo: replace(&png),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(f.trashed(), ["identities/acme/logo.png"]);
    assert_eq!(
        fs::read(f.dir.path().join("identities/acme/logo.png")).unwrap(),
        PNG
    );
}

#[test]
fn only_real_svg_documents_count_as_svg() {
    let f = Fixture::new();
    let html = f.put("a.svg", b"<html><body><svg></svg></body></html>");
    assert!(image_url(Path::new(&html)).is_err());
    let ok = f.put(
        "b.svg",
        b"\xef\xbb\xbf<?xml version=\"1.0\"?>\n<!-- made by hand -->\n<!DOCTYPE svg>\n<svg/>",
    );
    assert!(
        image_url(Path::new(&ok))
            .unwrap()
            .starts_with("data:image/svg+xml")
    );
}

#[test]
fn hand_written_items_missing_a_part_still_open() {
    let f = Fixture::new();
    f.put(
        "identities/acme/identity.toml",
        b"name = \"Acme\"\nids = [{ label = \"VAT\" }]\n\n[[payment_accounts]]\ncurrencies = [\"EUR\"]\n\n[[custom]]\nvalue = \"x\"\n",
    );
    let acme = load(&f.vault, "acme").unwrap().identity;
    assert_eq!(acme.ids[0].value, "");
    assert_eq!(acme.payment_accounts[0].id, "");
    assert_eq!(acme.custom[0].label, "");
}

#[test]
fn saving_gives_new_fields_a_key_and_new_accounts_an_id() {
    let f = Fixture::new();
    let mut acme = named("Acme");
    let field = |label: &str, key: Option<&str>| crate::model::CustomField {
        key: key.map(Into::into),
        label: label.into(),
        value: "v".into(),
        ..Default::default()
    };
    acme.custom = vec![
        field("Old", Some("vat_office")),
        field("VAT office", None),
        field("Poreska uprava (č)", None),
    ];
    let account = |id: &str, cur: &str| crate::model::PaymentAccount {
        id: id.into(),
        currencies: vec![cur.into()],
        ..Default::default()
    };
    acme.payment_accounts = vec![
        account("eur", "EUR"),
        account("", "EUR"),
        account("", "USD"),
        account(" ", ""),
    ];
    save(&f.vault, None, acme, None, &ImageChanges::default()).unwrap();
    let acme = load(&f.vault, "acme").unwrap().identity;
    let keys: Vec<_> = acme.custom.iter().map(|c| c.key.clone().unwrap()).collect();
    assert_eq!(keys, ["vat_office", "vat_office_2", "poreska_uprava_c"]);
    let ids: Vec<_> = acme
        .payment_accounts
        .iter()
        .map(|a| a.id.as_str())
        .collect();
    assert_eq!(ids, ["eur", "eur-2", "usd", "account"]);
}

#[test]
fn custom_fields_stay_tables_even_when_short() {
    let f = Fixture::new();
    let mut acme = named("Acme");
    acme.custom.push(crate::model::CustomField {
        key: Some("k".into()),
        label: "K".into(),
        ..Default::default()
    });
    save(&f.vault, None, acme, None, &ImageChanges::default()).unwrap();
    assert_eq!(
        f.read("identities/acme/identity.toml"),
        "format_version = 5\nname = \"Acme\"\n\n[[custom]]\nkey = \"k\"\nlabel = \"K\"\nvalue = \"\"\n"
    );
}

// scenario: COMP-22
#[test]
fn a_company_chooses_its_paper_size() {
    let f = Fixture::new();
    let slug = f.add("Acme Studio");
    let opened = load(&f.vault, &slug).unwrap();
    assert_eq!(opened.identity.paper(), "a4", "a company never set is A4");
    let letter = Identity {
        paper: Some("us-letter".into()),
        ..named("Acme Studio")
    };
    let revision = saved_revision(
        save(
            &f.vault,
            Some(&slug),
            letter,
            Some(&opened.revision),
            &ImageChanges::default(),
        )
        .unwrap(),
    );
    assert_eq!(
        f.read("identities/acme-studio/identity.toml"),
        "format_version = 5\nname = \"Acme Studio\"\npaper = \"us-letter\"\n"
    );
    assert_eq!(load(&f.vault, &slug).unwrap().identity.paper(), "us-letter");

    // Back to A4: the form sends none, and the file says nothing about paper.
    save(
        &f.vault,
        Some(&slug),
        named("Acme Studio"),
        Some(&revision),
        &ImageChanges::default(),
    )
    .unwrap();
    assert_eq!(
        f.read("identities/acme-studio/identity.toml"),
        "format_version = 5\nname = \"Acme Studio\"\n"
    );
}
