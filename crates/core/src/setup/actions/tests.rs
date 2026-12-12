use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::setup::Found;

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap(); // allow-direct-write
}

/// Every file under `dir` with its text, sorted, relative to `dir`.
fn listing(dir: &Path) -> Vec<(String, String)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        for e in fs::read_dir(dir).unwrap() {
            let p: PathBuf = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().display().to_string();
                out.push((rel, fs::read_to_string(&p).unwrap_or_default()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn names(dir: &Path) -> Vec<String> {
    listing(dir).into_iter().map(|(n, _)| n).collect()
}

fn ready(name: &str) -> Outcome {
    Outcome::Ready {
        name: name.into(),
        problems: vec![],
    }
}

// scenario: SETUP-02
#[test]
fn creating_a_vault_in_a_new_folder_writes_only_the_vault_files() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("Documents/Računi 2026");
    assert_eq!(create(&root, "Invoices", false).unwrap(), ready("Invoices"));
    assert_eq!(
        fs::read_to_string(root.join("vault.toml")).unwrap(),
        "format_version = 4\nname = \"Invoices\"\n"
    );
    assert_eq!(
        names(d.path()),
        [
            "Documents/Računi 2026/AGENTS.md",
            "Documents/Računi 2026/CLAUDE.md",
            "Documents/Računi 2026/vault.toml"
        ]
    );
    assert_eq!(open(&root).unwrap(), ready("Invoices"));
}

// scenario: SETUP-03
#[test]
fn creating_where_a_vault_exists_is_refused_and_writes_nothing() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"Old\"\n");
    let before = listing(d.path());
    assert_eq!(
        create(d.path(), "Invoices", true).unwrap(),
        Outcome::Refused {
            state: FolderState::Vault { name: "Old".into() }
        }
    );
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-04
#[test]
fn creating_among_other_files_waits_for_confirmation() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "old-invoice.pdf", "%PDF");
    let before = listing(d.path());
    assert_eq!(
        create(d.path(), "Invoices", false).unwrap(),
        Outcome::Refused {
            state: FolderState::NotAVault { items: 1 }
        }
    );
    assert_eq!(listing(d.path()), before);
    assert_eq!(
        create(d.path(), "Invoices", true).unwrap(),
        ready("Invoices")
    );
    assert_eq!(
        names(d.path()),
        ["AGENTS.md", "CLAUDE.md", "old-invoice.pdf", "vault.toml"]
    );
    assert_eq!(
        fs::read_to_string(d.path().join("old-invoice.pdf")).unwrap(),
        "%PDF"
    );
}

// scenario: SETUP-07
#[test]
fn making_a_folder_a_vault_adds_only_vault_toml_and_the_guide() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("Invoices Drive");
    put(&root, "2025/a.pdf", "%PDF");
    put(&root, "notes.txt", "hi");
    let mut expected = listing(&root);
    assert_eq!(
        create(&root, "Invoices Drive", true).unwrap(),
        ready("Invoices Drive")
    );
    expected.push((
        "AGENTS.md".into(),
        fs::read_to_string(root.join("AGENTS.md")).unwrap(),
    ));
    expected.push(("CLAUDE.md".into(), "@AGENTS.md\n".into()));
    expected.push((
        "vault.toml".into(),
        "format_version = 4\nname = \"Invoices Drive\"\n".into(),
    ));
    expected.sort();
    assert_eq!(listing(&root), expected);
}

// scenario: SETUP-08
#[test]
fn a_damaged_vault_is_refused_by_create_and_open() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "clients/a.toml", "name = \"A\"\n");
    let before = listing(d.path());
    let damaged = Outcome::Refused {
        state: FolderState::Damaged {
            found: Found {
                clients: 1,
                ..Found::default()
            },
            problem: "vault.toml is missing".into(),
            line: None,
        },
    };
    assert_eq!(create(d.path(), "X", true).unwrap(), damaged);
    assert_eq!(open(d.path()).unwrap(), damaged);
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-08
#[test]
fn repair_keeps_the_broken_file_and_writes_a_fresh_one() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("Invoices");
    put(&root, "vault.toml", "name = Invoices\n");
    put(&root, "clients/a.toml", "name = \"A\"\n");
    assert_eq!(repair(&root, "2026-12-07").unwrap(), ready("Invoices"));
    assert_eq!(
        fs::read_to_string(root.join("vault.toml.broken-2026-12-07")).unwrap(),
        "name = Invoices\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("vault.toml")).unwrap(),
        "format_version = 4\nname = \"Invoices\"\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("clients/a.toml")).unwrap(),
        "name = \"A\"\n"
    );
    assert_eq!(
        names(&root),
        [
            "AGENTS.md",
            "CLAUDE.md",
            "clients/a.toml",
            "vault.toml",
            "vault.toml.broken-2026-12-07"
        ]
    );
}

#[test]
fn repair_refuses_a_healthy_vault() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"Fine\"\n");
    let before = listing(d.path());
    assert_eq!(
        repair(d.path(), "s").unwrap(),
        Outcome::Refused {
            state: FolderState::Vault {
                name: "Fine".into()
            }
        }
    );
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-09
#[test]
fn a_newer_vault_is_refused_by_every_action() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "format_version = 99\n");
    let before = listing(d.path());
    for outcome in [
        open(d.path()),
        create(d.path(), "X", true),
        repair(d.path(), "s"),
    ] {
        assert!(matches!(
            outcome.unwrap(),
            Outcome::Refused {
                state: FolderState::TooNew { found: 99, .. }
            }
        ));
    }
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-10
#[test]
fn unreadable_files_are_listed_with_their_line_and_left_alone() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"V\"\n");
    put(d.path(), "clients/good.toml", "name = \"Good\"\n");
    put(
        d.path(),
        "clients/bad.toml",
        "name = \"Bad\"\ncountry = GB\n",
    );
    put(d.path(), "invoices/acme/2026/x-1.toml", "[lines\n");
    put(d.path(), ".duly/trash/old/broken.toml", "nope = \n");
    put(d.path(), "notes.txt", "not toml = = =");
    let before = listing(d.path());
    let Outcome::Ready { problems, .. } = open(d.path()).unwrap() else {
        panic!("not ready")
    };
    let found: Vec<_> = problems.iter().map(|p| (p.path.as_str(), p.line)).collect();
    assert_eq!(
        found,
        [
            ("clients/bad.toml", Some(2)),
            ("invoices/acme/2026/x-1.toml", Some(1))
        ]
    );
    assert!(!problems[0].message.is_empty());
    assert_eq!(listing(d.path()), before);
}

// scenario: SETUP-11
#[test]
fn opening_refreshes_the_guide_but_never_recreates_it() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"V\"\n");
    put(
        d.path(),
        "AGENTS.md",
        "Mine.\n<!-- app:start -->\nold\n<!-- app:end -->\n",
    );
    open(d.path()).unwrap();
    assert_eq!(
        fs::read_to_string(d.path().join("AGENTS.md")).unwrap(),
        format!("Mine.\n{}\n", guide::section())
    );
    fs::remove_file(d.path().join("AGENTS.md")).unwrap();
    open(d.path()).unwrap();
    assert_eq!(names(d.path()), ["vault.toml"]);
}

fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

// scenario: SETUP-10
#[cfg(unix)]
#[test]
fn a_guide_that_cannot_be_written_does_not_stop_the_vault_opening() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"V\"\n");
    put(
        d.path(),
        "AGENTS.md",
        "<!-- app:start -->\nold\n<!-- app:end -->\n",
    );
    set_mode(d.path(), 0o555);
    let outcome = open(d.path());
    set_mode(d.path(), 0o755);
    let Outcome::Ready { name, problems } = outcome.unwrap() else {
        panic!("not ready")
    };
    assert_eq!(name, "V");
    let paths: Vec<_> = problems.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["AGENTS.md"]);
}

// scenario: SETUP-10
#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_listed_is_a_problem_not_a_failure() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"V\"\n");
    put(d.path(), "clients/locked/a.toml", "x = 1\n");
    set_mode(&d.path().join("clients/locked"), 0o000);
    let outcome = open(d.path());
    set_mode(&d.path().join("clients/locked"), 0o755);
    let Outcome::Ready { problems, .. } = outcome.unwrap() else {
        panic!("not ready")
    };
    let paths: Vec<_> = problems.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["clients/locked"]);
}

// scenario: SETUP-07
#[test]
fn making_a_vault_leaves_the_users_own_agents_md_alone() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "AGENTS.md", "# My project rules\n");
    assert_eq!(create(d.path(), "Repo", true).unwrap(), ready("Repo"));
    assert_eq!(
        fs::read_to_string(d.path().join("AGENTS.md")).unwrap(),
        "# My project rules\n"
    );
    assert_eq!(
        fs::read_to_string(d.path().join("CLAUDE.md")).unwrap(),
        "@AGENTS.md\n"
    );
}

#[test]
fn the_problem_scan_skips_folders_that_are_not_the_vaults() {
    let d = tempfile::tempdir().unwrap();
    put(d.path(), "vault.toml", "name = \"V\"\n");
    put(d.path(), "Old stuff/broken.toml", "x = \n");
    put(d.path(), "output/x.toml", "x = \n");
    put(d.path(), "services.toml", "x = \n");
    let Outcome::Ready { problems, .. } = open(d.path()).unwrap() else {
        panic!("not ready")
    };
    let paths: Vec<_> = problems.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["services.toml"]);
}

// scenario: INV-05
#[test]
fn opening_a_format_1_vault_turns_its_note_groups_into_blocks() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "vault.toml",
        "format_version = 1\nname = \"Invoices\"\n\n[[note_groups]]\nname = \"eu\"\ncountries = [\"DE\"]\nnote = \"EU note\"\n",
    );
    assert_eq!(open(d.path()).unwrap(), ready("Invoices"));
    let block = fs::read_to_string(d.path().join("blocks/eu-note.toml")).unwrap();
    assert!(block.contains("text = \"EU note\""), "{block}");
    let settings = fs::read_to_string(d.path().join("vault.toml")).unwrap();
    assert!(!settings.contains("note_groups"), "{settings}");
}

#[test]
fn a_failed_note_group_step_is_a_problem_not_a_failure() {
    let d = tempfile::tempdir().unwrap();
    put(
        d.path(),
        "vault.toml",
        "format_version = 1\nname = \"Invoices\"\n\n[[note_groups]]\nname = \"eu\"\nnote = \"EU note\"\n",
    );
    // A file where the blocks folder should be: the block can't be written.
    put(d.path(), "blocks", "not a folder");
    let Outcome::Ready { problems, .. } = open(d.path()).unwrap() else {
        panic!("not ready");
    };
    assert!(
        problems
            .iter()
            .any(|p| p.path == "vault.toml" && p.message.contains("blocks")),
        "{problems:?}"
    );
    assert!(
        fs::read_to_string(d.path().join("vault.toml"))
            .unwrap()
            .contains("note_groups")
    );
}
