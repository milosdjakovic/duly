use std::fs;

use super::*;
use duly_core::history::{snapshot, start};
use duly_core::testing::{day, sample};
use std::path::Path;

const T1: &str = "2026-12-09T10:00:00+01:00";
const T2: &str = "2026-12-09T10:05:00+01:00";

fn setup() -> (
    tempfile::TempDir,
    duly_core::vault::Vault,
    tempfile::TempDir,
    GitHistory,
) {
    let (dir, vault) = sample();
    let cfg = tempfile::tempdir().unwrap();
    let git = GitHistory::new(cfg.path(), dir.path());
    start(&git, T1).unwrap();
    (dir, vault, cfg, git)
}

// scenario: HIST-01
#[test]
fn each_save_in_the_app_is_one_commit_saying_what_changed() {
    let (dir, vault, _cfg, git) = setup();
    let log0 = git.log(10).unwrap();
    assert_eq!(log0.len(), 1);
    assert_eq!(log0[0].message, "History started");
    assert!(
        log0[0]
            .files
            .iter()
            .any(|f| f == "clients/example-tech.toml")
    );

    // The app saves a client (an atomic write): one commit, in words, not marked as outside.
    let p = duly_core::vault::VaultPath::new("clients/example-tech.toml").unwrap();
    let mut c: duly_core::model::Client = vault.load(&p).unwrap().unwrap();
    c.name = "EXAMPLE TECH LTD".into();
    vault.save(&p, &c).unwrap();
    assert_eq!(
        snapshot(&git, dir.path(), T2).unwrap().as_deref(),
        Some("Client example-tech changed")
    );
    assert_eq!(
        snapshot(&git, dir.path(), T2).unwrap(),
        None,
        "nothing new, no commit"
    );

    let entries = git.log(10).unwrap();
    assert_eq!(entries[0].message, "Client example-tech changed");
    assert_eq!(entries[0].files, ["clients/example-tech.toml"]);
    assert_eq!(entries[0].at, T2);
    let recorded = git
        .file_at(&entries[0].id, "clients/example-tech.toml")
        .unwrap()
        .unwrap();
    assert!(recorded.contains("EXAMPLE TECH LTD"));
    let before = git
        .file_at(&entries[1].id, "clients/example-tech.toml")
        .unwrap()
        .unwrap();
    assert!(before.contains("EXAMPLE TECHNOLOGIES LTD"));
}

// scenario: HIST-02
#[test]
fn a_hand_edit_is_committed_as_changed_outside_the_app() {
    let (dir, _vault, _cfg, git) = setup();
    let inv = fs::read_dir(dir.path().join("invoices"))
        .unwrap()
        .flatten()
        .flat_map(|d| walk(&d.path()))
        .find(|p| p.extension().is_some_and(|e| e == "toml"))
        .unwrap();
    let text = fs::read_to_string(&inv).unwrap();
    fs::write(&inv, format!("{text}\n# by hand\n")).unwrap(); // allow-direct-write
    fs::write(dir.path().join("clients/new-one.toml"), "name = \"NEW\"\n").unwrap(); // allow-direct-write
    let first = snapshot(&git, dir.path(), T2).unwrap().unwrap();
    assert!(first.starts_with("Changed outside the app: "), "{first}");
    assert!(
        first.contains("Invoice AS-37/2026 changed"),
        "the number, read from the file: {first}"
    );
    assert!(first.contains("Client new-one created"), "{first}");

    // A file the app saved, then edited by hand: outside, though the app wrote it last time.
    let p = duly_core::vault::VaultPath::new("clients/example-tech.toml").unwrap();
    let c: duly_core::model::Client = _vault.load(&p).unwrap().unwrap();
    _vault
        .save(
            &p,
            &duly_core::model::Client {
                name: "BY THE APP".into(),
                ..c
            },
        )
        .unwrap();
    assert_eq!(
        snapshot(&git, dir.path(), T2).unwrap().as_deref(),
        Some("Client example-tech changed")
    );
    let f = dir.path().join("clients/example-tech.toml");
    let t = fs::read_to_string(&f).unwrap();
    fs::write(&f, t.replace("BY THE APP", "BY HAND")).unwrap(); // allow-direct-write
    assert_eq!(
        snapshot(&git, dir.path(), T2).unwrap().as_deref(),
        Some("Changed outside the app: Client example-tech changed")
    );

    fs::remove_file(dir.path().join("clients/new-one.toml")).unwrap();
    assert_eq!(
        snapshot(&git, dir.path(), T2).unwrap().as_deref(),
        Some("Changed outside the app: Client new-one deleted")
    );
}

fn walk(p: &Path) -> Vec<PathBuf> {
    if p.is_dir() {
        fs::read_dir(p)
            .unwrap()
            .flatten()
            .flat_map(|d| walk(&d.path()))
            .collect()
    } else {
        vec![p.to_path_buf()]
    }
}

// scenario: HIST-03
#[test]
fn the_vault_never_gets_a_git_folder_and_hidden_files_are_left_out() {
    let (dir, _vault, cfg, git) = setup();
    assert!(git.git_dir.starts_with(cfg.path().join("history")));
    assert!(!dir.path().join(".git").exists());
    fs::create_dir_all(dir.path().join(".duly")).unwrap();
    fs::write(dir.path().join(".duly/state"), "x").unwrap(); // allow-direct-write
    fs::write(dir.path().join(".DS_Store"), "x").unwrap(); // allow-direct-write
    fs::write(dir.path().join("vault.toml.123-1.tmp"), "x").unwrap(); // allow-direct-write
    assert_eq!(
        snapshot(&git, dir.path(), T2).unwrap(),
        None,
        "only hidden and temporary files changed"
    );
    assert!(!dir.path().join(".git").exists());
    // Two vaults with the same folder name keep separate histories.
    let other = tempfile::tempdir().unwrap();
    let twin = other.path().join(dir.path().file_name().unwrap());
    assert_ne!(git_dir(cfg.path(), &twin), git.git_dir);
}

// scenario: HIST-04
#[test]
fn stopping_keeps_or_deletes_the_history_and_starting_again_resumes() {
    let (dir, _vault, _cfg, git) = setup();
    fs::write(dir.path().join("clients/x.toml"), "name = \"X\"\n").unwrap(); // allow-direct-write
    snapshot(&git, dir.path(), T2).unwrap();
    // Kept: starting again goes on from there, with nothing new to record.
    start(&git, T2).unwrap();
    assert_eq!(git.log(10).unwrap().len(), 2);
    git.delete().unwrap();
    assert!(!git.git_dir.exists() && !git.kept());
    start(&git, T2).unwrap();
    assert_eq!(git.log(10).unwrap().len(), 1);
}

// scenario: HIST-05
#[test]
fn pushing_sends_the_history_to_the_repository_named() {
    let (dir, _vault, cfg, git) = setup();
    if !git.can_publish() {
        return;
    }
    let remote = cfg.path().join("remote.git");
    git2::Repository::init_bare(&remote).unwrap();
    git.publish(&remote.display().to_string()).unwrap();
    let r = git2::Repository::open_bare(&remote).unwrap();
    let head = r.refname_to_id("refs/heads/main").unwrap();
    assert_eq!(
        r.find_commit(head).unwrap().summary().ok().flatten(),
        Some("History started")
    );
    let err = git
        .publish(&dir.path().join("nowhere").display().to_string())
        .unwrap_err();
    assert!(!err.is_empty());
    let _ = day("2026-12-09");
}
