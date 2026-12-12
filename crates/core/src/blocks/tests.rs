use std::fs;
use std::path::Path;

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
    /// A copy of a whole fixture vault.
    fn sample(name: &str) -> Self {
        let f = Self::new();
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/vaults")
                .join(name),
            f.dir.path(),
        );
        f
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
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}

// scenario: INV-05
#[test]
fn a_v1_vault_gets_a_block_for_each_note_group_once() {
    let f = Fixture::sample("v1-sample");
    assert_eq!(adopt_note_groups(&f.vault).unwrap(), ["eu-note"]);

    let block: Block = toml::from_str(&f.read("blocks/eu-note.toml")).unwrap();
    assert_eq!(block.text.as_deref(), Some("VAT reverse charge applies."));
    assert!(block.is_auto());
    assert_eq!(block.placement.as_deref(), Some("after_lines"));
    assert_eq!(block.when.unwrap().country_groups, ["eu"]);
    assert!(
        f.read("blocks/eu-note.toml")
            .starts_with("format_version = 4\n")
    );

    let settings = f.read("vault.toml");
    assert!(!settings.contains("note_groups"), "{settings}");
    assert!(settings.contains("format_version = 4"), "{settings}");
    assert!(settings.contains("[country_groups]"), "{settings}");
    // The rest of the file is as it was, comments included.
    assert!(settings.contains("date_format = \"DD/MM/YYYY\"          # default for placeholders"));
    let loaded: VaultSettings = f.vault.load(&VaultSettings::path()).unwrap().unwrap();
    assert_eq!(loaded.country_groups["eu"], ["AT", "BE", "DE", "FR", "NL"]);

    // Nothing else is touched: the GB client has no note.
    let client = f.read("clients/example-tech.toml");
    assert!(client.starts_with("format_version = 1\n"), "{client}");

    // Again: nothing to do, nothing written.
    let before = f.read("vault.toml");
    assert!(adopt_note_groups(&f.vault).unwrap().is_empty());
    assert_eq!(f.read("vault.toml"), before);
    assert!(!f.exists("blocks/eu-note-2.toml"));
}

#[test]
fn a_client_whose_note_replaced_the_groups_keeps_it_that_way() {
    let f = Fixture::new();
    f.put(
        "vault.toml",
        "format_version = 1\nname = \"A\"\n\n[[note_groups]]\nname = \"eu\"\ncountries = [\"DE\"]\nnote = \"EU note\"\n\n[[note_groups]]\nname = \"silent\"\ncountries = [\"FR\"]\n",
    );
    f.put(
        "clients/de-own.toml",
        "name = \"DE own\"\ncountry = \"de\"\nnotes = \"Mine\"\n",
    );
    f.put(
        "clients/de-plain.toml",
        "name = \"DE plain\"\ncountry = \"DE\"\n",
    );
    f.put(
        "clients/us-own.toml",
        "name = \"US own\"\ncountry = \"US\"\nnotes = \"Mine\"\n",
    );
    // A group without a note gets no block, but stays a country group.
    assert_eq!(adopt_note_groups(&f.vault).unwrap(), ["eu-note"]);
    let own: Client = toml::from_str(&f.read("clients/de-own.toml")).unwrap();
    assert_eq!(own.exclude_blocks, ["eu-note"]);
    assert!(!f.read("clients/de-plain.toml").contains("exclude_blocks"));
    assert!(!f.read("clients/us-own.toml").contains("exclude_blocks"));
    let settings: VaultSettings = f.vault.load(&VaultSettings::path()).unwrap().unwrap();
    assert_eq!(settings.country_groups["silent"], ["FR"]);
}

#[test]
fn a_rerun_after_a_crash_reuses_the_block_it_wrote() {
    let f = Fixture::sample("v1-sample");
    adopt_note_groups(&f.vault).unwrap();
    // As if the app stopped before `note_groups` left vault.toml.
    let fixture = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/vaults/v1-sample/vault.toml"),
    )
    .unwrap();
    f.put("vault.toml", &fixture);
    assert!(adopt_note_groups(&f.vault).unwrap().is_empty());
    assert!(!f.exists("blocks/eu-note-2.toml"));
    assert!(!f.read("vault.toml").contains("note_groups"));
}

#[test]
fn a_different_block_with_the_same_name_is_left_alone() {
    let f = Fixture::sample("v1-sample");
    f.put(
        "blocks/eu-note.toml",
        "title = \"Mine\"\ntext = \"Other\"\n",
    );
    assert_eq!(adopt_note_groups(&f.vault).unwrap(), ["eu-note-2"]);
    assert_eq!(
        f.read("blocks/eu-note.toml"),
        "title = \"Mine\"\ntext = \"Other\"\n"
    );
}

fn auto_for(groups: &[&str]) -> Block {
    Block {
        title: "Auto".into(),
        auto: Some(true),
        text: Some("t".into()),
        when: Some(BlockWhen {
            country_groups: groups.iter().map(|g| (*g).to_owned()).collect(),
            ..BlockWhen::default()
        }),
        ..Block::default()
    }
}

fn client(country: &str) -> Client {
    Client {
        name: "C".into(),
        country: Some(country.into()),
        ..Client::default()
    }
}

fn eu() -> CountryGroups {
    CountryGroups::from([("eu".into(), vec!["DE".into(), "FR".into()])])
}

fn slugs_of(chosen: &Chosen) -> Vec<&str> {
    chosen.blocks.iter().map(|b| b.slug.as_str()).collect()
}

// scenario: INV-02
#[test]
fn an_automatic_block_follows_its_country_group_unless_the_client_leaves_it_out() {
    let all = vec![("eu-note".to_owned(), auto_for(&["eu"]))];
    let de = client("de");
    let facts = |c| InvoiceFacts {
        client: Some(("c", c)),
        ..InvoiceFacts::default()
    };
    assert_eq!(slugs_of(&choose(&all, &eu(), &facts(&de))), ["eu-note"]);
    assert_eq!(
        choose(&all, &eu(), &facts(&de)).blocks[0].reason,
        Reason::Auto
    );
    let us = client("US");
    assert!(choose(&all, &eu(), &facts(&us)).blocks.is_empty());
    let mut out = de.clone();
    out.exclude_blocks = vec!["eu-note".into()];
    assert!(choose(&all, &eu(), &facts(&out)).blocks.is_empty());
    // A group the vault doesn't have has no countries.
    let all = vec![("x".to_owned(), auto_for(&["nowhere"]))];
    assert!(choose(&all, &eu(), &facts(&de)).blocks.is_empty());
}

// scenario: INV-07
#[test]
fn a_block_the_client_lists_is_chosen_and_a_missing_one_is_reported() {
    let manual = Block {
        title: "Purpose".into(),
        placement: Some("payment".into()),
        ..Block::default()
    };
    let all = vec![
        ("purpose".to_owned(), manual),
        ("eu-note".to_owned(), auto_for(&["eu"])),
    ];
    let mut c = client("DE");
    c.blocks = vec!["purpose".into(), "gone".into()];
    let chosen = choose(
        &all,
        &eu(),
        &InvoiceFacts {
            client: Some(("c", &c)),
            ..InvoiceFacts::default()
        },
    );
    // after_lines prints before payment.
    assert_eq!(slugs_of(&chosen), ["eu-note", "purpose"]);
    assert_eq!(chosen.blocks[1].reason, Reason::Listed);
    assert_eq!(chosen.missing, ["gone"]);
    // Not listed and not automatic: not chosen.
    assert!(
        choose(&all, &eu(), &InvoiceFacts::default())
            .blocks
            .is_empty()
    );
}

#[test]
fn every_rule_given_must_hold() {
    let when = BlockWhen {
        countries: vec!["DE".into()],
        currencies: vec!["EUR".into()],
        identities: vec!["acme".into()],
        tags: vec!["retainer".into()],
        kinds: vec!["invoice".into()],
        ..BlockWhen::default()
    };
    let mut c = client("DE");
    c.tags = vec!["retainer".into()];
    let facts = InvoiceFacts {
        identity: Some("acme"),
        client: Some(("c", &c)),
        currency: Some("eur"),
        ..InvoiceFacts::default()
    };
    let groups = CountryGroups::new();
    assert!(matches(&when, &groups, &facts));
    assert!(!matches(
        &when,
        &groups,
        &InvoiceFacts {
            kind: Some("credit_note"),
            ..facts.clone()
        }
    ));
    assert!(!matches(
        &when,
        &groups,
        &InvoiceFacts {
            currency: Some("USD"),
            ..facts.clone()
        }
    ));
    let tags = ["retainer".to_owned()];
    let plain = client("DE");
    assert!(matches(
        &when,
        &groups,
        &InvoiceFacts {
            client: Some(("c", &plain)),
            tags: &tags,
            ..facts.clone()
        }
    ));
    let not_rs = BlockWhen {
        not_countries: vec!["RS".into()],
        ..BlockWhen::default()
    };
    let rs = client("rs");
    assert!(!matches(
        &not_rs,
        &groups,
        &InvoiceFacts {
            client: Some(("c", &rs)),
            ..InvoiceFacts::default()
        }
    ));
    assert!(matches(&not_rs, &groups, &InvoiceFacts::default()));
    // A rule from a later version: the app can't tell, so never automatically.
    let mut later = BlockWhen::default();
    later
        .extra
        .0
        .insert("weekday".into(), toml::Value::String("mon".into()));
    assert!(!matches(&later, &groups, &facts));
}

#[test]
fn a_new_block_gets_a_file_named_after_its_title_and_only_what_was_filled_in() {
    let f = Fixture::new();
    let block = Block {
        title: "  Purpose code ".into(),
        heading: Some(" ".into()),
        text: Some("Line one\nLine two\n\n".into()),
        fields: vec![
            BlockField {
                label: "Purpose code".into(),
                value: "280".into(),
                ..BlockField::default()
            },
            BlockField::default(),
        ],
        when: Some(BlockWhen {
            countries: vec![" de ".into(), "".into()],
            ..BlockWhen::default()
        }),
        ..Block::default()
    };
    let SaveResult::Saved { slug, revision } = save(&f.vault, None, block.clone(), None).unwrap()
    else {
        panic!()
    };
    assert_eq!(slug, "purpose-code");
    assert_eq!(
        f.read("blocks/purpose-code.toml"),
        "format_version = 4\ntitle = \"Purpose code\"\ntext = \"\"\"\nLine one\nLine two\"\"\"\n\n[[fields]]\nkey = \"purpose_code\"\nlabel = \"Purpose code\"\nvalue = \"280\"\n\n[when]\ncountries = [\"DE\"]\n"
    );
    // A second one with the same title gets its own file.
    let SaveResult::Saved { slug: second, .. } = save(&f.vault, None, block, None).unwrap() else {
        panic!()
    };
    assert_eq!(second, "purpose-code-2");
    // Saving against an old revision is refused.
    f.put("blocks/purpose-code.toml", "title = \"Changed\"\n");
    let edited = load(&f.vault, "purpose-code-2").unwrap().block;
    assert_eq!(
        save(
            &f.vault,
            Some("purpose-code"),
            edited.clone(),
            Some(&revision)
        )
        .unwrap(),
        SaveResult::ChangedOnDisk
    );
    assert!(save(&f.vault, None, Block::default(), None).is_err());
}

#[test]
fn hand_written_keys_survive_an_edit() {
    let f = Fixture::sample("v4-sample");
    let opened = load(&f.vault, "purpose-code").unwrap();
    let mut block = opened.block;
    block.order = Some(20);
    save(
        &f.vault,
        Some("purpose-code"),
        block,
        Some(&opened.revision),
    )
    .unwrap();
    let text = f.read("blocks/purpose-code.toml");
    assert!(text.contains("order = 20\n"), "{text}");
    assert!(text.contains("color = \"kept\"                       # a key the app doesn't know"));
}

#[test]
fn the_list_is_in_print_order_with_unreadable_files_last() {
    let f = Fixture::sample("v4-sample");
    f.put("blocks/broken.toml", "title = \n");
    let list = list(&f.vault).unwrap();
    let slugs: Vec<_> = list.iter().map(|c| c.slug.as_str()).collect();
    assert_eq!(slugs, ["eu-note", "purpose-code", "broken"]);
    assert!(list[2].problem.is_some());
}

#[test]
fn a_block_a_client_lists_or_leaves_out_is_not_deleted() {
    let f = Fixture::sample("v4-sample");
    assert_eq!(
        delete(&f.vault, "purpose-code").unwrap(),
        BlockDeleteResult::InUse {
            paths: vec!["clients/example-tech.toml".into()]
        }
    );
    f.put(
        "clients/other.toml",
        "name = \"O\"\nexclude_blocks = [\"eu-note\"]\n",
    );
    assert!(matches!(
        delete(&f.vault, "eu-note").unwrap(),
        BlockDeleteResult::InUse { .. }
    ));
    f.put("clients/other.toml", "name = \"O\"\n");
    assert_eq!(
        delete(&f.vault, "eu-note").unwrap(),
        BlockDeleteResult::Deleted
    );
    assert!(!f.exists("blocks/eu-note.toml"));
    assert!(delete(&f.vault, "eu-note").is_err());
}

// scenario: INV-09
#[test]
fn presets_are_editable_copies_for_any_country() {
    let presets = presets();
    let slugs: Vec<_> = presets.iter().map(|p| p.slug.as_str()).collect();
    assert_eq!(slugs, ["payment-reference", "purpose-code", "thank-you"]);
    assert!(
        presets
            .iter()
            .all(|p| p.block.source.as_deref() == Some(PRESET_SOURCE))
    );
    assert!(
        presets
            .iter()
            .all(|p| !p.block.is_auto() && p.block.when.is_none())
    );
}

#[test]
fn chosen_reads_the_vault() {
    let f = Fixture::sample("v4-sample");
    let c = client("DE");
    let chosen = chosen(
        &f.vault,
        &InvoiceFacts {
            client: Some(("c", &c)),
            ..InvoiceFacts::default()
        },
    )
    .unwrap();
    assert_eq!(slugs_of(&chosen), ["eu-note"]);
}

// scenario: INV-08
#[test]
fn country_groups_are_added_edited_and_deleted_unless_a_block_names_them() {
    let f = Fixture::sample("v4-sample");
    let state = load_groups(&f.vault).unwrap();
    assert_eq!(state.groups["eu"].len(), 5);
    let GroupChange::Done { revision } = save_group(
        &f.vault,
        "balkans",
        vec![" rs".into(), "BA".into(), "RS".into()],
        &state.revision,
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(
        load_groups(&f.vault).unwrap().groups["balkans"],
        ["RS", "BA"]
    );
    assert!(f.read("vault.toml").contains("balkans = [\"RS\", \"BA\"]"));
    // The comment on the table stays.
    assert!(
        f.read("vault.toml")
            .contains("[country_groups]                    # named")
    );
    assert_eq!(
        save_group(&f.vault, "x", vec![], &state.revision).unwrap(),
        GroupChange::ChangedOnDisk
    );
    assert!(save_group(&f.vault, "Bad Name", vec![], &revision).is_err());
    assert!(save_group(&f.vault, "x", vec!["Germany".into()], &revision).is_err());

    assert_eq!(
        delete_group(&f.vault, "eu", &revision).unwrap(),
        GroupChange::InUse {
            paths: vec!["blocks/eu-note.toml".into()]
        }
    );
    let GroupChange::Done { .. } = delete_group(&f.vault, "balkans", &revision).unwrap() else {
        panic!()
    };
    assert!(!f.read("vault.toml").contains("balkans"));
    assert_eq!(group_presets()[0].countries.len(), 27);
}

#[test]
fn the_client_form_sees_which_automatic_blocks_apply_to_them() {
    let f = Fixture::sample("v4-sample");
    let rows = for_client(&f.vault, Some("example-tech"), &client("FR")).unwrap();
    let view: Vec<_> = rows
        .iter()
        .map(|r| (r.slug.as_str(), r.auto, r.applies))
        .collect();
    assert_eq!(
        view,
        [("eu-note", true, true), ("purpose-code", false, false)]
    );
    let rows = for_client(&f.vault, None, &client("GB")).unwrap();
    assert!(!rows[0].applies);
}

#[test]
fn an_unreadable_client_keeps_the_step_open_until_it_is_fixed() {
    let f = Fixture::new();
    f.put(
        "vault.toml",
        "format_version = 1\nname = \"A\"\n\n[[note_groups]]\nname = \"eu\"\ncountries = [\"DE\"]\nnote = \"EU note\"\n",
    );
    f.put(
        "clients/a.toml",
        "name = \"A\"\ncountry = \"DE\"\nnotes = \"own\"\nbroken = \n",
    );
    let err = adopt_note_groups(&f.vault).unwrap_err();
    assert!(err.to_string().contains("clients/a.toml"), "{err}");
    assert_eq!(
        f.read("clients/a.toml"),
        "name = \"A\"\ncountry = \"DE\"\nnotes = \"own\"\nbroken = \n"
    );
    assert!(f.read("vault.toml").contains("note_groups"));
    // Fixed: the next open finishes, reusing the block.
    f.put(
        "clients/a.toml",
        "name = \"A\"\ncountry = \"DE\"\nnotes = \"own\"\n",
    );
    assert!(adopt_note_groups(&f.vault).unwrap().is_empty());
    let a: Client = toml::from_str(&f.read("clients/a.toml")).unwrap();
    assert_eq!(a.exclude_blocks, ["eu-note"]);
    assert!(!f.read("vault.toml").contains("note_groups"));
}

#[test]
fn leaving_a_block_out_wins_over_listing_it() {
    let manual = Block {
        title: "X".into(),
        ..Block::default()
    };
    let all = vec![("x".to_owned(), manual)];
    let mut c = client("DE");
    c.blocks = vec!["x".into()];
    let exclude = ["x".to_owned()];
    let facts = InvoiceFacts {
        client: Some(("c", &c)),
        exclude: &exclude,
        ..InvoiceFacts::default()
    };
    assert!(choose(&all, &eu(), &facts).blocks.is_empty());
}

#[test]
fn tags_match_whatever_their_case() {
    let when = BlockWhen {
        tags: vec!["Retainer".into()],
        ..BlockWhen::default()
    };
    let mut c = client("DE");
    c.tags = vec!["retainer".into()];
    assert!(matches(
        &when,
        &CountryGroups::new(),
        &InvoiceFacts {
            client: Some(("c", &c)),
            ..InvoiceFacts::default()
        }
    ));
}
