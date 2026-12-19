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
    fn sample(&self) {
        let text = fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/vaults/v8-sample/tax.toml"),
        )
        .unwrap();
        self.put("tax.toml", &text);
    }
}

fn preset(id: &str) -> TaxCode {
    presets(Some("RS"))
        .codes
        .into_iter()
        .find(|p| p.code.id == id)
        .unwrap()
        .code
}

// scenario: TAX-01
#[test]
fn without_a_file_there_are_no_codes_and_presets_for_the_companys_country() {
    let f = Fixture::new();
    let state = load(&f.vault).unwrap();
    assert!(state.file.codes.is_empty());
    assert_eq!(state.revision, "none");
    assert!(!f.dir.path().join("tax.toml").exists());

    let rs = presets(Some("rs"));
    let ids: Vec<&str> = rs.codes.iter().map(|p| p.code.id.as_str()).collect();
    assert!(ids.contains(&"rs-not-vat-registered"));
    assert!(
        ids.contains(&"eu-reverse-charge"),
        "any-country presets too"
    );
    assert_eq!(rs.thresholds[0].amount, Some(800_000_000));

    let de = presets(Some("DE"));
    assert!(de.codes.iter().all(|p| p.country.is_none()));
    assert_eq!(de.thresholds.len(), 2, "last year and this year");
    // Every preset's wording is marked as not yet confirmed, and is consistent.
    for p in presets(Some("RS")).codes {
        let c = check(&p.code);
        assert!(c.unconfirmed, "{}", p.code.id);
        assert!(c.warnings.is_empty(), "{}: {:?}", p.code.id, c.warnings);
    }
}

// scenario: TAX-02
#[test]
fn adding_a_preset_copies_it_and_the_first_code_becomes_the_default() {
    let f = Fixture::new();
    let mut file = load(&f.vault).unwrap().file;
    file.codes.push(preset("rs-not-vat-registered"));
    assert!(matches!(
        save(&f.vault, file, "none").unwrap(),
        SaveResult::Saved { .. }
    ));
    let text = f.read("tax.toml");
    assert!(
        text.contains("default = \"rs-not-vat-registered\""),
        "{text}"
    );
    assert!(text.contains("Not registered for VAT."));
    assert!(text.contains(PRESET_SOURCE));

    // Confirming the wording clears the reminder.
    let mut code = preset("rs-not-vat-registered");
    assert!(check(&code).unconfirmed);
    code.source = Some("Accountant, 2026-12".into());
    assert!(!check(&code).unconfirmed);
}

// scenario: TAX-03
#[test]
fn editing_a_code_keeps_hand_edits_and_other_codes() {
    let f = Fixture::new();
    f.sample();
    f.put(
        "tax.toml",
        &f.read("tax.toml").replace(
            "[[codes]]\nid = \"rs-standard\"",
            "# domestic\n[[codes]]\nid = \"rs-standard\"\nmemo = \"mine\"",
        ),
    );
    let state = load(&f.vault).unwrap();
    let mut file = state.file;
    let code = file
        .codes
        .iter_mut()
        .find(|c| c.id == "rs-standard")
        .unwrap();
    code.label = "Domestic VAT 20 %".into();
    code.counts_toward_threshold = Some(true);
    assert!(matches!(
        save(&f.vault, file, &state.revision).unwrap(),
        SaveResult::Saved { .. }
    ));
    let text = f.read("tax.toml");
    assert!(text.contains("label = \"Domestic VAT 20 %\""));
    assert!(text.contains("# domestic"));
    assert!(text.contains("memo = \"mine\""));
    assert!(text.contains("# Fictional sample tax codes"));
    assert!(
        text.contains("counts_toward_threshold = false"),
        "other code untouched"
    );
}

// scenario: TAX-03
#[test]
fn a_change_on_disk_since_opening_is_not_overwritten() {
    let f = Fixture::new();
    f.sample();
    let state = load(&f.vault).unwrap();
    f.put(
        "tax.toml",
        &format!("{}\n# edited elsewhere\n", f.read("tax.toml")),
    );
    assert_eq!(
        save(&f.vault, state.file, &state.revision).unwrap(),
        SaveResult::ChangedOnDisk
    );
    assert!(f.read("tax.toml").contains("# edited elsewhere"));

    // A file created elsewhere while the form had none.
    let g = Fixture::new();
    g.sample();
    assert_eq!(
        save(&g.vault, TaxFile::default(), "none").unwrap(),
        SaveResult::ChangedOnDisk
    );
}

// scenario: TAX-04
#[test]
fn category_rate_and_note_that_disagree_are_warned_about() {
    let standard_without_rate = TaxCode {
        label: "VAT".into(),
        category: "S".into(),
        ..Default::default()
    };
    assert!(check(&standard_without_rate).warnings[0].contains("above 0 %"));

    let outside_with_rate = TaxCode {
        label: "Odd".into(),
        category: "O".into(),
        rate_bp: Some(2000),
        note: Some("Why".into()),
        ..Default::default()
    };
    assert!(check(&outside_with_rate).warnings[0].contains("should be 0 %"));

    let no_reason = TaxCode {
        label: "Exempt".into(),
        category: "E".into(),
        ..Default::default()
    };
    assert!(check(&no_reason).warnings[0].contains("why no VAT"));
    // Outside the scope of VAT (O): the note is optional, so none is no warning.
    let outside_without_note = TaxCode {
        category: "O".into(),
        ..no_reason.clone()
    };
    assert!(check(&outside_without_note).warnings.is_empty());
    let with_code = TaxCode {
        exemption_code: Some("VATEX-EU-132".into()),
        ..no_reason
    };
    assert!(check(&with_code).warnings.is_empty());

    let unknown = TaxCode {
        label: "X".into(),
        category: "Q".into(),
        rate_bp: Some(100),
        ..Default::default()
    };
    assert!(check(&unknown).warnings[0].contains("isn't a standard category"));
}

// scenario: TAX-05
#[test]
fn a_new_code_gets_an_id_from_its_label_that_never_changes() {
    let f = Fixture::new();
    f.sample();
    let state = load(&f.vault).unwrap();
    let mut file = state.file;
    file.codes.push(TaxCode {
        label: "Serbian VAT 20 %".into(),
        category: "S".into(),
        rate_bp: Some(2000),
        ..Default::default()
    });
    // The same preset added again gets its own id too.
    file.codes.push(preset("rs-standard"));
    save(&f.vault, file, &state.revision).unwrap();
    let state = load(&f.vault).unwrap();
    let ids: Vec<&str> = state.file.codes.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "rs-not-vat-registered",
            "rs-services-abroad",
            "rs-standard",
            "serbian-vat-20",
            "rs-standard-2"
        ]
    );

    let mut file = state.file;
    file.codes[3].label = "Domestic".into();
    save(&f.vault, file, &state.revision).unwrap();
    assert_eq!(load(&f.vault).unwrap().file.codes[3].id, "serbian-vat-20");
}

// scenario: TAX-06
#[test]
fn every_place_that_names_a_code_is_found() {
    let f = Fixture::new();
    f.sample();
    f.put(
        "services.toml",
        "[[services]]\nslug = \"dev\"\nname = \"Dev\"\ntax = \"rs-standard\"\n",
    );
    f.put(
        "clients/acme.toml",
        "name = \"Acme\"\ntax = \"rs-standard\"\n",
    );
    f.put(
        "identities/me/identity.toml",
        "name = \"Me\"\ntax = \"rs-not-vat-registered\"\n",
    );
    f.put(
        "schedules/acme.toml",
        "client = \"acme\"\n[[lines]]\ntax = \"rs-standard\"\n",
    );
    f.put(
        "clients/broken.toml",
        "name = \"Broken\ntax = \"rs-standard\"",
    );

    let mut standard = uses(&f.vault, "rs-standard").unwrap();
    standard.sort();
    assert_eq!(
        standard,
        [
            "clients/acme.toml",
            "clients/broken.toml",
            "schedules/acme.toml",
            "services.toml"
        ]
    );
    let mut own = uses(&f.vault, "rs-not-vat-registered").unwrap();
    own.sort();
    assert_eq!(
        own,
        ["identities/me/identity.toml", "tax.toml (the default code)"]
    );
    assert!(uses(&f.vault, "rs-services-abroad").unwrap().is_empty());
}

// scenario: TAX-06
#[test]
fn deleting_checks_uses_and_the_revision_in_one_step() {
    let f = Fixture::new();
    f.sample();
    let rev = load(&f.vault).unwrap().revision;
    f.put(
        "clients/acme.toml",
        "name = \"Acme\"\ntax = \"rs-standard\"\n",
    );
    assert_eq!(
        delete(&f.vault, "rs-standard", &rev).unwrap(),
        TaxDeleteResult::InUse {
            paths: vec!["clients/acme.toml".into()]
        }
    );
    assert_eq!(
        delete(&f.vault, "rs-not-vat-registered", &rev).unwrap(),
        TaxDeleteResult::InUse {
            paths: vec!["tax.toml (the default code)".into()]
        }
    );
    assert_eq!(
        delete(&f.vault, "rs-services-abroad", "stale").unwrap(),
        TaxDeleteResult::ChangedOnDisk
    );
    assert_eq!(
        delete(&f.vault, "rs-services-abroad", &rev).unwrap(),
        TaxDeleteResult::Deleted
    );
    let file = load(&f.vault).unwrap().file;
    assert!(file.code("rs-services-abroad").is_none());
    assert!(file.code("rs-standard").is_some());
    assert!(delete(&f.vault, "nope", &load(&f.vault).unwrap().revision).is_err());
}

// scenario: TAX-07
#[test]
fn a_line_gets_the_most_specific_code() {
    let f = Fixture::new();
    f.sample();
    let file = load(&f.vault).unwrap().file;
    let id = |named: &[Option<&str>], country: Option<&str>, company: Option<&str>| {
        resolve(&file, named, country, company).map(|c| c.id.clone())
    };
    // Something named wins, in the order given; unknown ids are skipped.
    assert_eq!(
        id(&[Some("nope"), Some("rs-standard")], Some("DE"), None).as_deref(),
        Some("rs-standard")
    );
    // A company that isn't registered names its code: every client gets it.
    assert_eq!(
        id(&[None, Some("rs-not-vat-registered")], Some("RS"), None).as_deref(),
        Some("rs-not-vat-registered")
    );
    // Automatic: the first rule that matches the client's country.
    assert_eq!(
        id(&[], Some("DE"), None).as_deref(),
        Some("rs-services-abroad")
    );
    assert_eq!(id(&[], Some("RS"), None).as_deref(), Some("rs-standard"));
    // Nothing matches: the default.
    let only_domestic = TaxFile {
        codes: file
            .codes
            .iter()
            .filter(|c| c.id != "rs-services-abroad")
            .cloned()
            .collect(),
        ..file.clone()
    };
    assert_eq!(
        resolve(&only_domestic, &[], Some("DE"), None).map(|c| c.id.as_str()),
        Some("rs-not-vat-registered")
    );
    assert!(resolve(&TaxFile::default(), &[Some("x")], None, None).is_none());
}

// scenario: TAX-10
#[test]
fn a_company_shows_which_code_each_kind_of_client_gets() {
    let f = Fixture::new();
    f.sample();
    let file = load(&f.vault).unwrap().file;
    let rows = |tax: Option<&str>| {
        for_company(&file, tax, None, Some("RS"), Some("acme"))
            .into_iter()
            .map(|r| (r.country, r.code))
            .collect::<Vec<_>>()
    };
    // Automatic: its own country first, then each country a rule names, then everyone else.
    assert_eq!(
        rows(None),
        [
            (Some("RS".to_string()), Some("rs-standard".to_string())),
            (None, Some("rs-services-abroad".to_string())),
        ]
    );
    // A company that names its code: every client gets it.
    assert_eq!(
        rows(Some("rs-not-vat-registered")),
        [(None, Some("rs-not-vat-registered".to_string()))]
    );
    // Home and abroad: two rows.
    assert_eq!(
        for_company(
            &file,
            Some("rs-not-vat-registered"),
            Some("rs-services-abroad"),
            Some("RS"),
            Some("acme")
        )
        .into_iter()
        .map(|r| (r.country, r.code))
        .collect::<Vec<_>>(),
        [
            (
                Some("RS".to_string()),
                Some("rs-not-vat-registered".to_string())
            ),
            (None, Some("rs-services-abroad".to_string())),
        ]
    );
    // No codes at all: nothing to show.
    assert!(for_company(&TaxFile::default(), None, None, Some("RS"), None).is_empty());
}

// scenario: TAX-14
#[test]
fn a_us_company_gets_presets_for_clients_at_home_and_abroad() {
    let us = presets(Some("us"));
    let own: Vec<&TaxCode> = us
        .codes
        .iter()
        .filter(|p| p.country.as_deref() == Some("US"))
        .map(|p| &p.code)
        .collect();
    let ids: Vec<&str> = own.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["us-no-sales-tax", "us-outside-us-tax"]);
    assert!(us.codes.iter().all(|p| p.country.as_deref() != Some("RS")));
    assert!(us.thresholds.is_empty(), "no VAT, no single threshold");
    for c in own {
        let checked = check(c);
        assert!(checked.unconfirmed, "{}", c.id);
        assert!(
            checked.warnings.is_empty(),
            "{}: {:?}",
            c.id,
            checked.warnings
        );
        // Picked on the company, not by a rule that would reach other companies' clients.
        assert!(c.when.is_none(), "{}", c.id);
    }
}

#[test]
fn a_company_naming_a_code_for_clients_abroad_uses_it() {
    let f = Fixture::new();
    f.sample();
    fs::create_dir_all(f.dir.path().join("identities/acme")).unwrap();
    fs::write(
        // allow-direct-write
        f.dir.path().join("identities/acme/identity.toml"),
        "name = \"Acme\"\ntax_abroad = \"rs-services-abroad\"\n",
    )
    .unwrap();
    assert_eq!(
        uses(&f.vault, "rs-services-abroad").unwrap(),
        ["identities/acme/identity.toml"]
    );
}

// scenario: TAX-18
#[test]
fn limits_come_preset_by_the_company_s_country() {
    let short = |c: &str| {
        presets(Some(c))
            .thresholds
            .iter()
            .map(|t| {
                format!(
                    "{} {} {} {}",
                    t.amount.unwrap_or(0),
                    t.currency.as_deref().unwrap_or(""),
                    t.window.as_deref().unwrap_or(""),
                    t.basis.as_deref().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(short("rs"), ["800000000 RSD rolling paid"]);
    assert_eq!(short("GB"), ["9000000 GBP rolling supplied"]);
    assert_eq!(
        short("DE"),
        [
            "2500000 EUR previous-year supplied",
            "10000000 EUR calendar-year supplied"
        ]
    );
    assert_eq!(
        short("HR"),
        [
            "6000000 EUR previous-year supplied",
            "6000000 EUR calendar-year supplied"
        ]
    );
    assert!(short("FR").is_empty(), "not known: none");
}

// scenario: TAX-20
#[test]
fn the_vat_switch_names_its_codes_for_a_serbian_company() {
    let switch = presets(Some("rs"))
        .vat_switch
        .expect("Serbia has a VAT switch");
    assert_eq!(switch.off, "rs-not-vat-registered");
    assert_eq!(switch.home, "rs-standard");
    assert_eq!(switch.abroad, "rs-services-abroad");
    // Each names a preset offered with it, so the form can copy a missing one.
    let ids: Vec<String> = presets(Some("RS"))
        .codes
        .into_iter()
        .map(|p| p.code.id)
        .collect();
    for id in [&switch.off, &switch.home, &switch.abroad] {
        assert!(ids.contains(id), "{id}");
    }
    // Countries without a pair keep the two pickers only.
    assert!(presets(Some("DE")).vat_switch.is_none());
    assert!(presets(Some("US")).vat_switch.is_none());
    assert!(presets(None).vat_switch.is_none());
}

// scenario: TAX-20
#[test]
fn off_gives_every_client_the_off_code_and_on_splits_home_and_abroad() {
    let switch = presets(Some("RS")).vat_switch.unwrap();
    let file = TaxFile {
        codes: [&switch.off, &switch.home, &switch.abroad]
            .map(|id| preset(id))
            .to_vec(),
        ..Default::default()
    };
    let rows = |tax: &str, abroad: Option<&str>| -> Vec<(Option<String>, Option<String>)> {
        for_company(&file, Some(tax), abroad, Some("RS"), None)
            .into_iter()
            .map(|r| (r.country, r.code))
            .collect()
    };
    assert_eq!(rows(&switch.off, None), [(None, Some(switch.off.clone()))]);
    assert_eq!(
        rows(&switch.home, Some(&switch.abroad)),
        [
            (Some("RS".to_owned()), Some(switch.home.clone())),
            (None, Some(switch.abroad.clone()))
        ]
    );
}

// scenario: TAX-22
#[test]
fn the_serbian_presets_speak_english_only() {
    assert_eq!(
        preset("rs-not-vat-registered").note.as_deref(),
        Some("Not registered for VAT.")
    );
    // In the VAT system, the reason for no VAT abroad is the company's to write (TAX-21).
    assert_eq!(preset("rs-services-abroad").note, None);
}
