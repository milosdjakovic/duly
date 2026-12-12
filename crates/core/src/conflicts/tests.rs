use std::fs;

use super::*;
use crate::pdf::tests::{day, sample};

#[test]
fn the_copy_names_of_each_sync_service_are_known() {
    assert_eq!(original_stem("example-tech 2"), Some("example-tech"));
    assert_eq!(original_stem("example-tech (1)"), Some("example-tech"));
    assert_eq!(
        original_stem("example-tech (Mia's conflicted copy 2026-12-09)"),
        Some("example-tech")
    );
    assert_eq!(
        original_stem("example-tech.sync-conflict-20261209-101500-ABCDEF1"),
        Some("example-tech")
    );
    assert_eq!(original_stem("example-tech"), None);
    assert_eq!(original_stem("acme-2"), None, "a slug ending in a number");
    assert_eq!(original_stem("notes (draft)"), None);
    assert_eq!(original_stem("x ()"), None);
}

// scenario: EXP-04
#[test]
fn a_conflict_copy_is_found_and_either_text_can_be_kept() {
    let (dir, vault) = sample();
    let client = dir.path().join("clients/example-tech.toml");
    let mine = fs::read_to_string(&client).unwrap();
    let theirs = mine.replace("EXAMPLE TECHNOLOGIES LTD", "EXAMPLE TECH LTD");
    fs::write(dir.path().join("clients/example-tech 2.toml"), &theirs).unwrap(); // allow-direct-write
    // A copy with no original, or not a record, isn't a conflict.
    fs::write(dir.path().join("clients/other 2.toml"), "x").unwrap(); // allow-direct-write
    fs::write(dir.path().join("clients/example-tech.txt"), "x").unwrap(); // allow-direct-write
    fs::write(dir.path().join("clients/example-tech 2.txt"), "x").unwrap(); // allow-direct-write

    let found = find(&vault).unwrap();
    let c = Conflict {
        original: "clients/example-tech.toml".into(),
        copy: "clients/example-tech 2.toml".into(),
    };
    assert_eq!(found, std::slice::from_ref(&c));
    let t = texts(&vault, &c).unwrap();
    assert_eq!(
        (t.original.as_str(), t.copy.as_str()),
        (mine.as_str(), theirs.as_str())
    );

    resolve(&vault, &c, true).unwrap();
    assert_eq!(fs::read_to_string(&client).unwrap(), theirs);
    assert!(!dir.path().join("clients/example-tech 2.toml").exists());
    assert!(find(&vault).unwrap().is_empty());
    let mut trashed = Vec::new();
    let mut todo = vec![dir.path().join(".duly/trash")];
    while let Some(d) = todo.pop() {
        for e in fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                todo.push(p);
            } else {
                trashed.push(fs::read_to_string(p).unwrap());
            }
        }
    }
    trashed.sort();
    let mut both = vec![mine.clone(), theirs.clone()];
    both.sort();
    assert_eq!(
        trashed, both,
        "both texts are in the trash: nothing is lost"
    );
    // Only a conflict the app found can be resolved.
    let made_up = Conflict {
        original: "clients/example-tech.toml".into(),
        copy: "vault.toml".into(),
    };
    assert!(resolve(&vault, &made_up, false).is_err());
    assert!(dir.path().join("vault.toml").exists());

    // Keeping the original: the copy goes.
    fs::write(dir.path().join("clients/example-tech (1).toml"), &mine).unwrap(); // allow-direct-write
    let c = find(&vault).unwrap().remove(0);
    resolve(&vault, &c, false).unwrap();
    assert_eq!(fs::read_to_string(&client).unwrap(), theirs);
    assert!(!dir.path().join("clients/example-tech (1).toml").exists());
    // One that's gone can't be resolved again.
    assert!(resolve(&vault, &c, false).is_err());
}

// scenario: EXP-05
#[test]
fn two_invoices_of_a_company_with_one_number_are_listed() {
    let (dir, vault) = sample();
    assert!(
        duplicate_numbers(&vault, day("2026-12-09"))
            .unwrap()
            .is_empty()
    );
    let one = dir.path().join("invoices/acme-studio/2026/as-37-2026.toml");
    fs::copy(
        &one,
        dir.path()
            .join("invoices/acme-studio/2026/as-37-2026-b.toml"),
    )
    .unwrap();
    let d = duplicate_numbers(&vault, day("2026-12-09")).unwrap();
    assert_eq!(
        d,
        [DuplicateNumber {
            company: "acme-studio".into(),
            number: "AS-37/2026".into(),
            paths: vec![
                "invoices/acme-studio/2026/as-37-2026-b.toml".into(),
                "invoices/acme-studio/2026/as-37-2026.toml".into()
            ],
        }]
    );
}
