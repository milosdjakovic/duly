use std::fs;
use std::path::Path;

use super::*;
use crate::vault::migrations;

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap(); // allow-direct-write
}

fn listing(root: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for e in walk(root) {
        let text = if e.is_file() {
            fs::read_to_string(&e).unwrap()
        } else {
            String::new()
        };
        out.push((e.strip_prefix(root).unwrap().display().to_string(), text));
    }
    out.sort();
    out
}

fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        }
        out.push(p);
    }
    out
}

#[test]
fn a_folder_that_does_not_exist_is_missing() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(inspect(&d.path().join("gone")), FolderState::Missing);
}

#[test]
fn a_folder_with_only_hidden_files_is_empty() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), ".DS_Store", "x");
    assert_eq!(inspect(d.path()), FolderState::Empty);
}

// scenario: SETUP-07
#[test]
fn a_folder_with_other_files_is_not_a_vault() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "notes.txt", "x");
    put(d.path(), "Old PDFs/a.pdf", "x");
    assert_eq!(inspect(d.path()), FolderState::NotAVault { items: 2 });
}

#[test]
fn a_vault_is_named_from_vault_toml() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"Računi\"\n");
    assert_eq!(
        inspect(d.path()),
        FolderState::Vault {
            name: "Računi".into()
        }
    );
}

#[test]
fn a_vault_without_a_name_is_named_after_its_folder() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("My Invoices");
    put(&root, "vault.toml", "format_version = 1\n");
    assert_eq!(
        inspect(&root),
        FolderState::Vault {
            name: "My Invoices".into()
        }
    );
}

// scenario: SETUP-08
#[test]
fn vault_folders_without_vault_toml_are_a_damaged_vault_and_nothing_is_written() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "clients/a.toml", "name = \"A\"\n");
    put(d.path(), "clients/b.toml", "name = \"B\"\n");
    put(d.path(), "identities/acme/identity.toml", "");
    put(d.path(), "invoices/acme/2025/x-1.toml", "");
    put(d.path(), "invoices/acme/2026/x-2.toml", "");
    put(d.path(), "invoices/acme/2026/x-3.toml", "");
    let before = listing(d.path());
    assert_eq!(
        inspect(d.path()),
        FolderState::Damaged {
            found: Found {
                identities: 1,
                clients: 2,
                invoices: 3,
                schedules: 0
            },
            problem: "vault.toml is missing".into(),
            line: None,
        }
    );
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-08
#[test]
fn an_unreadable_vault_toml_is_a_damaged_vault_with_the_line() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "vault.toml",
        "format_version = 1\nname = Invoices\n",
    );
    let FolderState::Damaged {
        found,
        problem,
        line,
    } = inspect(d.path())
    else {
        panic!("expected damaged");
    };
    assert_eq!(found, Found::default());
    assert_eq!(line, Some(2));
    assert!(
        problem.starts_with("vault.toml can't be read: "),
        "{problem}"
    );
}

// scenario: SETUP-09
#[test]
fn a_vault_from_a_newer_version_is_too_new_and_unchanged() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "vault.toml",
        "format_version = 99\nname = \"Future\"\n",
    );
    let before = listing(d.path());
    assert_eq!(
        inspect(d.path()),
        FolderState::TooNew {
            found: 99,
            supported: migrations::CURRENT
        }
    );
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-06
#[test]
fn a_folder_that_appears_while_waiting_is_found() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("iCloud Invoices");
    let mut waits = 0;
    let state = inspect_patiently(&root, 3, || {
        waits += 1;
        if waits == 2 {
            put(&root, "vault.toml", "name = \"Late\"\n");
        }
    });
    assert_eq!(
        state,
        FolderState::Vault {
            name: "Late".into()
        }
    );
    assert_eq!(waits, 2);
}

// scenario: SETUP-06
#[test]
fn a_folder_that_never_appears_is_missing_after_all_tries() {
    let d = tempfile::tempdir().unwrap();
    let mut waits = 0;
    let state = inspect_patiently(&d.path().join("gone"), 3, || waits += 1);
    assert_eq!(state, FolderState::Missing);
    assert_eq!(waits, 2);
}

// scenario: SETUP-04
#[test]
fn hidden_and_odd_entries_count_as_other_files() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join(".git")).unwrap();
    put(d.path(), ".DS_Store", "x");
    assert_eq!(inspect(d.path()), FolderState::NotAVault { items: 1 });
    let e = tempfile::tempdir().unwrap();
    put(e.path(), "Report 1:2.txt", "x");
    assert_eq!(inspect(e.path()), FolderState::NotAVault { items: 1 });
}

// scenario: SETUP-06
#[test]
fn a_vault_toml_still_in_the_cloud_is_unreachable_not_damaged() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), ".vault.toml.icloud", "placeholder");
    put(d.path(), "clients/a.toml", "name = \"A\"\n");
    assert!(matches!(inspect(d.path()), FolderState::Unreachable { .. }));
    let e = tempfile::tempdir().unwrap();
    put(e.path(), ".vault.toml.icloud", "placeholder");
    assert!(matches!(inspect(e.path()), FolderState::Unreachable { .. }));
}
