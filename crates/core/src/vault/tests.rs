//! Tests of the typed layer (`Vault`) against a real folder. They use copies of `fixtures/vaults/`.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::*;
use crate::model::{DueTerms, VaultSettings};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/vaults")
        .join(name)
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            fs::copy(entry.path(), dest).unwrap();
        }
    }
}

/// A temp copy of a fixture vault.
fn sample(name: &str) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&fixture(name), dir.path());
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, vault)
}

fn empty() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, vault)
}

fn p(s: &str) -> VaultPath {
    VaultPath::new(s).unwrap()
}

fn text(v: &Vault, path: &VaultPath) -> String {
    v.store().read(path).unwrap().unwrap()
}

/// A small record with a nested table and an array of tables, for merge tests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Thing {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    terms: Option<DueTerms>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Item {
    label: String,
}

impl Record for Thing {
    const KIND: &'static str = "thing";
}

/// Settings-like record with a list of tables, for merge tests.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Groups {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    default_identity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    terms: Option<DueTerms>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    groups: Vec<Group>,
    #[serde(
        flatten,
        default,
        skip_serializing_if = "crate::model::Extra::is_empty"
    )]
    extra: crate::model::Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Group {
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    note: String,
    #[serde(
        flatten,
        default,
        skip_serializing_if = "crate::model::Extra::is_empty"
    )]
    extra: crate::model::Extra,
}

impl Record for Groups {
    const KIND: &'static str = "groups";
}

fn every_toml_file(v: &Vault, dir: &VaultPath, out: &mut Vec<VaultPath>) {
    for e in v.store().list(dir).unwrap() {
        match e.kind {
            EntryKind::Folder => every_toml_file(v, &e.path, out),
            EntryKind::File if e.path.as_str().ends_with(".toml") => out.push(e.path),
            EntryKind::File => {}
        }
    }
}

#[test]
fn every_fixture_file_parses_and_is_current_or_older() {
    let (_d, v) = sample("v1-sample");
    let mut files = Vec::new();
    every_toml_file(&v, &VaultPath::root(), &mut files);
    assert!(files.len() >= 4, "{files:?}");
    for path in files {
        let doc = parse(&path, &text(&v, &path)).unwrap();
        assert!(migrations::version_of(&path, &doc).unwrap() <= migrations::CURRENT);
    }
}

// scenario: VAULT-06
#[test]
fn vault_settings_load_and_round_trip_byte_identical() {
    let (_d, v) = sample("v4-sample");
    let path = VaultSettings::path();
    let before = text(&v, &path);
    let settings: VaultSettings = v.load(&path).unwrap().unwrap();
    assert_eq!(settings.default_identity.as_deref(), Some("acme-studio"));
    assert_eq!(settings.terms.as_ref().unwrap().days, Some(14));
    assert_eq!(settings.country_groups["eu"].len(), 5);
    assert_eq!(v.save(&path, &settings).unwrap(), Saved::Unchanged);
    assert_eq!(text(&v, &path), before);
}

// scenario: VAULT-04
#[test]
fn changing_a_value_keeps_comments_and_other_lines() {
    let (_d, v) = sample("v4-sample");
    let path = VaultSettings::path();
    let before = text(&v, &path);
    let mut settings: VaultSettings = v.load(&path).unwrap().unwrap();
    settings.terms.as_mut().unwrap().days = Some(30);
    assert_eq!(v.save(&path, &settings).unwrap(), Saved::Written);
    assert_eq!(text(&v, &path), before.replace("days = 14", "days = 30"));
}

#[test]
fn unknown_keys_survive_at_top_level_and_nested() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    v.store()
        .write(
            &path,
            "format_version = 4\nname = \"A\"\nfrom_future = true # keep me\n\n\
             [terms]\ntype = \"net\"\ndays = 14\ngrace = 3\n\n\
             [[items]]\nlabel = \"one\"\ncolor = \"red\"\n\n[extra]\nx = 1\n",
        )
        .unwrap();
    let mut thing: Thing = v.load(&path).unwrap().unwrap();
    thing.name = "B".into();
    thing.terms.as_mut().unwrap().days = Some(30);
    thing.items[0].label = "uno".into();
    v.save(&path, &thing).unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = \"B\"\nfrom_future = true # keep me\n\n\
         [terms]\ntype = \"net\"\ndays = 30\ngrace = 3\n\n\
         [[items]]\nlabel = \"uno\"\ncolor = \"red\"\n\n[extra]\nx = 1\n"
    );
}

// scenario: VAULT-05
#[test]
fn clearing_a_known_field_removes_it() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    v.store()
        .write(
            &path,
            "format_version = 4\nname = \"A\"\nnote = \"hi\"\nmine = 1\n",
        )
        .unwrap();
    let mut thing: Thing = v.load(&path).unwrap().unwrap();
    thing.note = None;
    v.save(&path, &thing).unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = \"A\"\nmine = 1\n"
    );
}

#[test]
fn the_format_version_stays_when_a_record_is_saved_without_its_extras() {
    let (_d, v) = empty();
    let path = VaultSettings::path();
    v.store()
        .write(&path, "format_version = 4\nname = \"A\"\n")
        .unwrap();
    let fresh = VaultSettings {
        name: Some("B".into()),
        ..VaultSettings::default()
    };
    v.save(&path, &fresh).unwrap();
    assert_eq!(text(&v, &path), "format_version = 4\nname = \"B\"\n");
}

#[test]
fn only_label_value_lists_are_written_inline() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    let thing = Thing {
        name: "A".into(),
        note: None,
        terms: None,
        items: vec![Item { label: "x".into() }],
    };
    v.save(&path, &thing).unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = \"A\"\nitems = [\n  { label = \"x\" },\n]\n"
    );
    let groups = Groups {
        groups: vec![Group {
            name: "eu".into(),
            ..Group::default()
        }],
        ..Groups::default()
    };
    v.save(&p("things/g.toml"), &groups).unwrap();
    assert_eq!(
        text(&v, &p("things/g.toml")),
        "format_version = 4\n\n[[groups]]\nname = \"eu\"\n"
    );
}

#[test]
fn inline_tables_stay_inline() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    v.store()
        .write(
            &path,
            "format_version = 4\nname = \"A\"\nterms = { type = \"net\", days = 14, grace = 3 }\n",
        )
        .unwrap();
    let mut thing: Thing = v.load(&path).unwrap().unwrap();
    thing.terms.as_mut().unwrap().days = Some(30);
    v.save(&path, &thing).unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = \"A\"\nterms = { type = \"net\", days = 30, grace = 3 }\n"
    );
}

#[test]
fn adding_and_removing_array_elements_replaces_the_array() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    let mut thing = Thing {
        name: "A".into(),
        note: None,
        terms: None,
        items: vec![Item {
            label: "one".into(),
        }],
    };
    v.save(&path, &thing).unwrap();
    thing.items.push(Item {
        label: "two".into(),
    });
    v.save(&path, &thing).unwrap();
    assert_eq!(v.load::<Thing>(&path).unwrap().unwrap(), thing);
    thing.items.clear();
    v.save(&path, &thing).unwrap();
    assert_eq!(text(&v, &path), "format_version = 4\nname = \"A\"\n");
}

#[test]
fn new_file_has_version_first_and_new_tables_go_last() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    let mut thing = Thing {
        name: "A".into(),
        note: None,
        terms: None,
        items: vec![],
    };
    assert_eq!(v.save(&path, &thing).unwrap(), Saved::Written);
    assert_eq!(text(&v, &path), "format_version = 4\nname = \"A\"\n");
    thing.note = Some("n".into());
    thing.terms = Some(DueTerms {
        kind: "net".into(),
        days: Some(7),
        extra: Default::default(),
    });
    v.save(&path, &thing).unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = \"A\"\nnote = \"n\"\n\n[terms]\ntype = \"net\"\ndays = 7\n"
    );
}

#[test]
fn an_older_file_gets_the_current_version_when_saved_and_keeps_its_formatting() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    v.store()
        .write(&path, "name = 'A'   # literal string\n")
        .unwrap();
    // A file without `format_version` is version 1: read as it is, written as the current one.
    let mut thing: Thing = v.load(&path).unwrap().unwrap();
    thing.note = Some("n".into());
    v.save(&path, &thing).unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = 'A'   # literal string\nnote = \"n\"\n"
    );
}

/// Saves `before` as the file, applies `change` to the loaded record, returns the new file text.
/// The file is current (`format_version` first, left out of `before` and the result).
fn edit(before: &str, change: impl FnOnce(&mut Groups)) -> String {
    let (_d, v) = empty();
    let path = p("things/g.toml");
    let version = format!("format_version = {}\n", migrations::CURRENT);
    v.store()
        .write(&path, &format!("{version}{before}"))
        .unwrap();
    let mut groups: Groups = v.load(&path).unwrap().unwrap();
    change(&mut groups);
    v.save(&path, &groups).unwrap();
    text(&v, &path)
        .strip_prefix(&version)
        .expect("the version stays first")
        .to_owned()
}

// scenario: VAULT-04
#[test]
fn comment_above_a_changed_key_stays() {
    let after = edit(
        "name = \"A\"\n\n# shown on PDFs\n\"language\" = \"en\"\n",
        |s| s.language = Some("de".into()),
    );
    assert_eq!(
        after,
        "name = \"A\"\n\n# shown on PDFs\n\"language\" = \"de\"\n"
    );
}

#[test]
fn comment_above_a_removed_key_moves_to_the_next_key() {
    let after = edit("# My vault\nname = \"A\"\nlanguage = \"en\"\n", |s| {
        s.name = None
    });
    assert_eq!(after, "# My vault\nlanguage = \"en\"\n");
    let after = edit(
        "name = \"A\"\n# Terms\nlanguage = \"en\"\n\n# Due\n[terms]\ntype = \"net\"\n",
        |s| s.language = None,
    );
    assert_eq!(
        after,
        "name = \"A\"\n# Terms\n\n# Due\n[terms]\ntype = \"net\"\n"
    );
}

const TWO_GROUPS: &str = "[[groups]]\nname = \"eu\"\ncolor = \"blue\"\n\n\
                          [[groups]]\nname = \"us\" # comment\ncolor = \"red\"\n";

// scenario: VAULT-03
#[test]
fn removing_an_array_element_keeps_the_others_unknown_keys() {
    let after = edit(TWO_GROUPS, |s| {
        s.groups.remove(0);
    });
    assert_eq!(
        after,
        "[[groups]]\nname = \"us\" # comment\ncolor = \"red\"\n"
    );
}

// scenario: VAULT-03
#[test]
fn reordering_array_elements_moves_their_unknown_keys_with_them() {
    let after = edit(TWO_GROUPS, |s| s.groups.swap(0, 1));
    assert_eq!(
        after,
        "[[groups]]\nname = \"us\" # comment\ncolor = \"red\"\n\n\
         [[groups]]\nname = \"eu\"\ncolor = \"blue\"\n"
    );
}

#[test]
fn editing_an_array_element_keeps_its_unknown_keys() {
    let after = edit(TWO_GROUPS, |s| s.groups[1].note = "Hi".into());
    assert_eq!(after, format!("{TWO_GROUPS}note = \"Hi\"\n"));
}

#[test]
fn adding_to_an_inline_array_keeps_it_inline_with_unknown_keys() {
    let after = edit("groups = [{ name = \"a\", color = \"x\" }]\n", |s| {
        let mut g = s.groups[0].clone();
        g.name = "b".into();
        g.extra = Default::default();
        s.groups.push(g);
    });
    assert_eq!(
        after,
        "groups = [{ name = \"a\", color = \"x\" }, { name = \"b\" }]\n"
    );
}

#[test]
fn clearing_a_table_removes_it_with_its_extras() {
    // Extras belong to their table: clearing the table in Duly removes them too.
    let after = edit(
        "name = \"A\"\n\n[terms]\ntype = \"net\"\ngrace = 3\n\n[terms.extra]\nx = 1\n",
        |s| s.terms = None,
    );
    assert_eq!(after, "name = \"A\"\n");
}

#[test]
fn clearing_a_table_keeps_keys_the_record_type_does_not_carry() {
    // Safety net for record types without `extra`: the merge keeps what it didn't read.
    let (_d, v) = empty();
    let path = p("things/a.toml");
    v.store()
        .write(
            &path,
            "format_version = 4\nname = \"A\"\n\n[terms]\ntype = \"net\"\ngrace = 3\n",
        )
        .unwrap();
    let mut thing: Thing = v.load(&path).unwrap().unwrap();
    thing.terms = None;
    v.save(&path, &thing).unwrap();
    // `grace` is carried by DueTerms.extra, so it goes with the table.
    assert_eq!(text(&v, &path), "format_version = 4\nname = \"A\"\n");
    v.store()
        .write(&path, "format_version = 4\nname = \"A\"\nmine = 1\n")
        .unwrap();
    let thing: Thing = v.load(&path).unwrap().unwrap();
    v.save(
        &path,
        &Thing {
            note: Some("n".into()),
            ..thing
        },
    )
    .unwrap();
    assert_eq!(
        text(&v, &path),
        "format_version = 4\nname = \"A\"\nmine = 1\nnote = \"n\"\n"
    );
}

#[test]
fn defaults_are_not_added_to_hand_written_elements() {
    let after = edit("[[groups]]\nname = \"a\"\n", |s| s.name = Some("X".into()));
    assert_eq!(after, "name = \"X\"\n[[groups]]\nname = \"a\"\n");
}

// scenario: VAULT-02
#[test]
fn hand_added_fields_stay_with_their_item_when_renaming_and_adding_in_one_save() {
    let after = edit(TWO_GROUPS, |s| {
        s.groups[0].name = "europe".into();
        let mut g = s.groups[1].clone();
        g.name = "uk".into();
        g.extra = Default::default();
        s.groups.push(g);
    });
    let (_d, v) = empty();
    v.store().write(&p("things/g.toml"), &after).unwrap();
    let s: Groups = v.load(&p("things/g.toml")).unwrap().unwrap();
    let colors: Vec<_> = s
        .groups
        .iter()
        .map(|g| {
            (
                g.name.as_str(),
                g.extra.0.get("color").and_then(|c| c.as_str()),
            )
        })
        .collect();
    assert_eq!(
        colors,
        vec![("europe", Some("blue")), ("us", Some("red")), ("uk", None)]
    );
}

#[test]
fn extras_survive_a_trip_through_the_ui() {
    // The UI gets records as JSON and sends them back; dates and nested tables must survive.
    let (_d, v) = empty();
    let path = VaultSettings::path();
    let original = "format_version = 4\nname = \"A\"\nsince = 2026-01-31\nlimits = { max = 3, tags = [\"x\"] }\n";
    v.store().write(&path, original).unwrap();
    let s: VaultSettings = v.load(&path).unwrap().unwrap();
    let json = serde_json::to_string(&s).unwrap();
    let back: VaultSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(back, s);
    assert_eq!(v.save(&path, &back).unwrap(), Saved::Unchanged);
    assert_eq!(text(&v, &path), original);
}

#[test]
fn concurrent_saves_do_not_corrupt_the_file() {
    let (_d, v) = sample("v4-sample");
    let v = std::sync::Arc::new(v);
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let v = v.clone();
            std::thread::spawn(move || {
                let path = VaultSettings::path();
                let mut s: VaultSettings = v.load(&path).unwrap().unwrap();
                s.language = Some(format!("l{i}"));
                v.save(&path, &s).unwrap();
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let s: VaultSettings = v.load(&VaultSettings::path()).unwrap().unwrap();
    assert!(s.language.unwrap().starts_with('l'));
    assert_eq!(s.country_groups.len(), 1);
}

// scenario: VAULT-07
#[test]
fn newer_format_is_refused_and_file_untouched() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    let newer = format!(
        "format_version = {}\nname = \"A\"\n",
        migrations::CURRENT + 1
    );
    v.store().write(&path, &newer).unwrap();
    assert!(matches!(
        v.load::<Thing>(&path),
        Err(VaultError::TooNew { .. })
    ));
    let thing = Thing {
        name: "B".into(),
        note: None,
        terms: None,
        items: vec![],
    };
    assert!(matches!(
        v.save(&path, &thing),
        Err(VaultError::TooNew { .. })
    ));
    assert_eq!(text(&v, &path), newer);
}

// scenario: VAULT-09
#[test]
fn broken_files_give_errors_not_data_loss() {
    let (_d, v) = empty();
    let path = p("things/a.toml");
    v.store().write(&path, "name = \n").unwrap();
    assert!(matches!(
        v.load::<Thing>(&path),
        Err(VaultError::Parse { .. })
    ));
    v.store().write(&path, "note = \"no name\"\n").unwrap();
    assert!(matches!(
        v.load::<Thing>(&path),
        Err(VaultError::Invalid { .. })
    ));
    let thing = Thing {
        name: "B".into(),
        note: None,
        terms: None,
        items: vec![],
    };
    assert!(v.save(&path, &thing).is_err());
    assert_eq!(text(&v, &path), "note = \"no name\"\n");
}

#[test]
fn missing_record_loads_as_none_and_delete_moves_to_trash() {
    let (d, v) = sample("v4-sample");
    assert_eq!(v.load::<Thing>(&p("things/none.toml")).unwrap(), None);
    v.delete(&VaultSettings::path()).unwrap();
    assert_eq!(
        v.load::<VaultSettings>(&VaultSettings::path()).unwrap(),
        None
    );
    assert!(d.path().join(".duly/trash").is_dir());
}

#[test]
fn errors_serialize_for_the_ui() {
    let err = VaultError::TooNew {
        path: "vault.toml".into(),
        found: 3,
        supported: 1,
    };
    assert_eq!(
        serde_json::to_string(&err).unwrap(),
        r#"{"kind":"too_new","path":"vault.toml","found":3,"supported":1}"#
    );
}

#[test]
fn a_v2_company_reads_as_v3_and_its_tax_keeps_its_meaning() {
    use crate::model::Identity;
    let (_d, v) = sample("v2-sample");
    let path = Identity::path("acme-studio").unwrap();
    let mut company: Identity = v.load(&path).unwrap().unwrap();
    assert_eq!(company.tax_abroad, None);
    company.tax = Some("rs-not-vat-registered".into());
    // A v2 company's one code is for every client.
    assert_eq!(company.tax_for(Some("GB")), Some("rs-not-vat-registered"));
    v.save(&path, &company).unwrap();
    let written = text(&v, &path);
    assert!(written.starts_with("format_version = 4\n"), "{written}");
    assert!(!written.contains("tax_abroad"), "{written}");
}
