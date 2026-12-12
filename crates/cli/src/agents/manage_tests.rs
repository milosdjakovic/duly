use std::fs;
use std::path::Path;

use super::manage;
use crate::config::{AgentVault, AppConfig, ConfigStore};
use duly_core::testing::sample;

/// Runs `duly agents …` with `answer` standing in for the person at the terminal.
fn agents(args: &[&str], cfg: &Path, answer: Result<bool, String>) -> (i32, String, usize) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut out = Vec::new();
    let mut asked = 0;
    let mut ask = |_: &str| {
        asked += 1;
        answer.clone()
    };
    let code = manage::run(&args, cfg, &mut out, &mut ask);
    (code, String::from_utf8(out).unwrap(), asked)
}

/// A config the app wrote: a recent vault and a key a newer version added.
fn app_config(cfg: &Path) -> String {
    let text = "current_vault = \"/elsewhere\"\nfuture_key = \"kept\"\n";
    fs::write(cfg.join("config.toml"), text).unwrap(); // allow-direct-write
    text.into()
}

fn read(cfg: &Path) -> AppConfig {
    ConfigStore::new(cfg).load("test").0
}

// scenario: AGENT-09
#[test]
fn granting_needs_a_person_and_a_yes() {
    let (vault, _v) = sample();
    let vault = vault.path().display().to_string();
    let cfg = tempfile::tempdir().unwrap();
    let before = app_config(cfg.path());
    let file = cfg.path().join("config.toml");

    // An agent (no terminal) or a "no" changes nothing.
    let no_terminal = Err("needs you at a terminal".to_owned());
    for args in [
        vec!["on"],
        vec!["allow", vault.as_str(), "--access", "drafts"],
    ] {
        let (code, _, asked) = agents(&args, cfg.path(), no_terminal.clone());
        assert_eq!((code, asked), (1, 1), "{args:?}");
        let (code, _, _) = agents(&args, cfg.path(), Ok(false));
        assert_eq!(code, 1, "{args:?}");
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
    }

    // A yes turns agents on and allows the vault; the rest of the file stays.
    assert_eq!(agents(&["on"], cfg.path(), Ok(true)).0, 0);
    let (code, _, _) = agents(
        &["allow", &vault, "--access", "drafts"],
        cfg.path(),
        Ok(true),
    );
    assert_eq!(code, 0);
    let c = read(cfg.path());
    assert!(c.agents.enabled);
    assert_eq!(
        c.agents.vaults,
        vec![AgentVault {
            // Stored as the real folder (on macOS the temp folder's /var is /private/var).
            path: fs::canonicalize(&vault).unwrap().display().to_string(),
            access: "drafts".into(),
            ..Default::default()
        }]
    );
    assert_eq!(c.current_vault.as_deref(), Some("/elsewhere"));
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .contains("future_key = \"kept\"")
    );

    // Allowing again changes the access; the list shows it.
    agents(&["allow", &vault, "--access", "read"], cfg.path(), Ok(true));
    assert_eq!(read(cfg.path()).agents.vaults[0].access, "read");
    let (code, out, asked) = agents(&[], cfg.path(), Ok(true));
    assert_eq!((code, asked), (0, 0));
    assert!(out.contains("Agents are on."), "{out}");
    assert!(out.contains(&format!("{vault}  read only")), "{out}");
}

// scenario: AGENT-09
#[test]
fn taking_access_away_never_asks() {
    let (vault, _v) = sample();
    let vault = vault.path().display().to_string();
    let cfg = tempfile::tempdir().unwrap();
    app_config(cfg.path());
    agents(&["on"], cfg.path(), Ok(true));
    agents(&["allow", &vault], cfg.path(), Ok(true));
    assert_eq!(read(cfg.path()).agents.vaults[0].access, "read");

    let refuse = Err("never asked".to_owned());
    assert_eq!(agents(&["remove", &vault], cfg.path(), refuse.clone()).2, 0);
    assert!(read(cfg.path()).agents.vaults.is_empty());
    assert_eq!(agents(&["off"], cfg.path(), refuse).2, 0);
    assert!(!read(cfg.path()).agents.enabled);
    let (_, out, _) = agents(&[], cfg.path(), Ok(true));
    assert!(
        out.contains("Agents are off. `duly agents on` turns them on."),
        "{out}"
    );
}

// scenario: AGENT-09
#[test]
fn only_a_vault_and_a_known_access_are_allowed() {
    let (vault, _v) = sample();
    let vault = vault.path().display().to_string();
    let cfg = tempfile::tempdir().unwrap();
    let not_a_vault = tempfile::tempdir().unwrap();
    let other = not_a_vault.path().display().to_string();
    assert_eq!(agents(&["allow", &other], cfg.path(), Ok(true)).0, 1);
    assert_eq!(
        agents(&["allow", &vault, "--access", "all"], cfg.path(), Ok(true)).0,
        2
    );
    assert_eq!(agents(&["allow"], cfg.path(), Ok(true)).0, 2);
    assert_eq!(agents(&["sideways"], cfg.path(), Ok(true)).0, 2);
    assert!(read(cfg.path()).agents.vaults.is_empty());
}

// scenario: AGENT-09
#[cfg(unix)]
#[test]
fn a_vault_is_the_same_however_its_path_is_written() {
    let (vault, _v) = sample();
    let real = fs::canonicalize(vault.path()).unwrap();
    let cfg = tempfile::tempdir().unwrap();
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("vault-link");
    std::os::unix::fs::symlink(&real, &link).unwrap();

    // Allowed through `..`: stored as the real folder, the path agents ask with.
    let roundabout = real.join("..").join(real.file_name().unwrap());
    let (code, _, _) = agents(
        &["allow", &roundabout.display().to_string()],
        cfg.path(),
        Ok(true),
    );
    assert_eq!(code, 0);
    let stored: Vec<String> = read(cfg.path())
        .agents
        .vaults
        .iter()
        .map(|v| v.path.clone())
        .collect();
    assert_eq!(stored, [real.display().to_string()]);

    // Removed through a link to it: gone, not "wasn't allowed".
    let (code, said, _) = agents(
        &["remove", &link.display().to_string()],
        cfg.path(),
        Ok(true),
    );
    assert_eq!(code, 0);
    assert!(said.contains("no longer"), "{said}");
    assert!(read(cfg.path()).agents.vaults.is_empty());
}
