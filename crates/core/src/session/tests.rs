use crate::config::ConfigStore;
use std::fs;

use super::*;

struct Env {
    dir: tempfile::TempDir,
}

impl Env {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }
    fn session(&self) -> Session {
        let dir = self.dir.path().join("config");
        Session::load(Box::new(ConfigStore::new(&dir)), dir)
    }
    fn started(&self, now: &str) -> Session {
        let mut s = self.session();
        s.start(now, 3, || {}).unwrap();
        s
    }
    fn vault_path(&self, name: &str) -> String {
        self.dir.path().join(name).display().to_string()
    }
}

fn opened(status: &Status) -> Option<(&str, &str)> {
    status
        .vault
        .as_ref()
        .map(|v| (v.name.as_str(), v.path.as_str()))
}

// scenario: SETUP-01
#[test]
fn a_fresh_start_has_no_vault_no_notice_and_no_recents() {
    let env = Env::new();
    let mut s = env.session();
    let status = s.start("t1", 3, || panic!("nothing to wait for")).unwrap();
    assert_eq!(
        status,
        Status {
            vault: None,
            notice: None,
            recent: vec![],
            warning: None
        }
    );
    assert!(
        !env.dir.path().join("config").exists(),
        "a fresh start writes nothing"
    );
}

// scenario: SETUP-02
#[test]
fn a_created_vault_is_open_and_first_in_recents() {
    let env = Env::new();
    let mut s = env.started("t1");
    let path = env.vault_path("Invoices");
    assert!(matches!(
        s.create(&path, "Invoices", false, None, "t2").unwrap(),
        Outcome::Ready { .. }
    ));
    let status = s.status();
    assert_eq!(opened(&status), Some(("Invoices", path.as_str())));
    assert_eq!(
        status.recent,
        [RecentEntry {
            path: path.clone(),
            name: "Invoices".into(),
            last_opened: "t2".into(),
            missing: false
        }]
    );
}

// scenario: SETUP-05
#[test]
fn a_restart_reopens_the_last_vault() {
    let env = Env::new();
    let path = env.vault_path("Invoices");
    env.started("t1")
        .create(&path, "Invoices", false, None, "t2")
        .unwrap();
    let status = env
        .session()
        .start("t3", 3, || panic!("no wait needed"))
        .unwrap();
    assert_eq!(opened(&status), Some(("Invoices", path.as_str())));
    assert_eq!(status.notice, None);
    assert_eq!(status.recent[0].last_opened, "t3");
}

// scenario: SETUP-06
#[test]
fn a_missing_last_vault_gives_a_notice_and_changes_nothing() {
    let env = Env::new();
    let path = env.vault_path("Invoices");
    env.started("t1")
        .create(&path, "Invoices", false, None, "t2")
        .unwrap();
    fs::rename(&path, env.vault_path("Moved")).unwrap();
    let config_before = fs::read_to_string(env.dir.path().join("config/config.toml")).unwrap();

    let mut waits = 0;
    let mut s = env.session();
    let status = s.start("t3", 3, || waits += 1).unwrap();
    assert_eq!(waits, 2);
    assert_eq!(status.vault, None);
    assert_eq!(
        status.notice,
        Some(Notice {
            path: path.clone(),
            name: "Invoices".into(),
            state: FolderState::Missing
        })
    );
    assert_eq!(
        status.recent,
        [RecentEntry {
            path: path.clone(),
            name: "Invoices".into(),
            last_opened: "t2".into(),
            missing: true
        }]
    );
    assert!(!Path::new(&path).exists(), "nothing was created");
    assert_eq!(
        fs::read_to_string(env.dir.path().join("config/config.toml")).unwrap(),
        config_before
    );
}

// scenario: SETUP-06
#[test]
fn locating_a_moved_vault_replaces_its_recent_entry() {
    let env = Env::new();
    let old = env.vault_path("Invoices");
    let new = env.vault_path("Moved");
    env.started("t1")
        .create(&old, "Invoices", false, None, "t2")
        .unwrap();
    fs::rename(&old, &new).unwrap();
    let mut s = env.started("t3");
    assert!(matches!(
        s.open(&new, Some(&old), "t4").unwrap(),
        Outcome::Ready { .. }
    ));
    let status = s.status();
    assert_eq!(status.notice, None);
    let paths: Vec<_> = status.recent.iter().map(|r| r.path.as_str()).collect();
    assert_eq!(paths, [new.as_str()]);
}

// scenario: SETUP-13
#[test]
fn switching_vaults_is_remembered_for_the_next_start() {
    let env = Env::new();
    let a = env.vault_path("A");
    let b = env.vault_path("B");
    let mut s = env.started("t1");
    s.create(&a, "A", false, None, "t2").unwrap();
    s.create(&b, "B", false, None, "t3").unwrap();
    s.open(&a, None, "t4").unwrap();
    let status = env.started("t5");
    assert_eq!(status.current_path(), Some(a.as_str()));
    let names: Vec<_> = status.status().recent.into_iter().map(|r| r.name).collect();
    assert_eq!(names, ["A", "B"]);
}

#[test]
fn a_refused_folder_leaves_the_open_vault_and_config_alone() {
    let env = Env::new();
    let a = env.vault_path("A");
    let mut s = env.started("t1");
    s.create(&a, "A", false, None, "t2").unwrap();
    let other = env.dir.path().join("Other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("x.pdf"), "%PDF").unwrap(); // allow-direct-write
    let other = other.display().to_string();
    assert!(matches!(
        s.open(&other, None, "t3").unwrap(),
        Outcome::Refused { .. }
    ));
    assert!(matches!(
        s.create(&other, "O", false, None, "t3").unwrap(),
        Outcome::Refused { .. }
    ));
    assert_eq!(s.current_path(), Some(a.as_str()));
    assert_eq!(s.status().recent.len(), 1);
}

// scenario: SETUP-12
#[test]
fn forgetting_the_open_vault_keeps_it_open_until_the_next_start() {
    let env = Env::new();
    let a = env.vault_path("A");
    let mut s = env.started("t1");
    s.create(&a, "A", false, None, "t2").unwrap();
    let status = s.forget(&a).unwrap();
    assert_eq!(status.recent, vec![]);
    assert!(Path::new(&a).join("vault.toml").exists());
    let status = env.started("t3").status();
    assert_eq!((status.vault, status.notice), (None, None));
}

// scenario: SETUP-11
#[test]
fn restore_guide_writes_it_back_into_the_open_vault() {
    let env = Env::new();
    let a = env.vault_path("A");
    let mut s = env.started("t1");
    s.create(&a, "A", false, None, "t2").unwrap();
    fs::remove_file(Path::new(&a).join("AGENTS.md")).unwrap();
    s.restore_guide().unwrap();
    assert!(Path::new(&a).join("AGENTS.md").exists());
}

// scenario: SETUP-06
#[test]
fn repairing_a_located_vault_replaces_its_recent_entry() {
    let env = Env::new();
    let old = env.vault_path("Invoices");
    let new = env.vault_path("Moved");
    env.started("t1")
        .create(&old, "Invoices", false, None, "t2")
        .unwrap();
    fs::rename(&old, &new).unwrap();
    fs::remove_file(Path::new(&new).join("vault.toml")).unwrap();
    fs::create_dir(Path::new(&new).join("clients")).unwrap();
    let mut s = env.started("t3");
    assert!(matches!(
        s.repair(&new, Some(&old), "x", "t4").unwrap(),
        Outcome::Ready { .. }
    ));
    let paths: Vec<_> = s.status().recent.into_iter().map(|r| r.path).collect();
    assert_eq!(paths, [new]);
}

// scenario: VAULT-18
#[test]
fn problems_are_looked_at_again_when_asked() {
    let env = Env::new();
    let mut s = env.started("t1");
    let path = env.vault_path("Invoices");
    s.create(&path, "Invoices", false, None, "t2").unwrap();
    assert_eq!(s.refresh_problems().unwrap(), vec![]);
    let broken = std::path::Path::new(&path).join("clients/acme.toml");
    fs::create_dir_all(broken.parent().unwrap()).unwrap();
    fs::write(&broken, "name = ").unwrap();
    let found = s.refresh_problems().unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(s.status().vault.unwrap().problems, found);
    fs::write(&broken, "name = \"Acme\"\n").unwrap();
    assert_eq!(s.refresh_problems().unwrap(), vec![]);
    assert_eq!(s.status().vault.unwrap().problems, vec![]);
}

// scenario: APP-01
#[test]
fn the_appearance_is_system_until_chosen_and_kept_per_machine() {
    let env = Env::new();
    let mut s = env.session();
    assert_eq!(s.appearance(), "system");
    s.set_appearance("dark").unwrap();
    assert_eq!(env.session().appearance(), "dark", "kept after a restart");
    assert!(s.set_appearance("blue").is_err());
    assert_eq!(env.session().appearance(), "dark");
    s.set_appearance("system").unwrap();
    assert_eq!(env.session().appearance(), "system");
    let text = fs::read_to_string(env.dir.path().join("config/config.toml")).unwrap();
    assert!(
        !text.contains("appearance"),
        "system is the default, not written: {text}"
    );
}

// scenario: NOTIFY-04
#[test]
fn the_background_switches_are_this_computers_and_off_at_first() {
    let env = Env::new();
    let mut s = env.session();
    let b = s.background();
    assert!(!b.tray && !b.at_login && !b.daily, "all off at first");
    let config = env.dir.path().join("config/config.toml");
    let before = fs::read_to_string(&config).unwrap_or_default();
    assert!(
        !before.contains("background"),
        "off isn't written: {before}"
    );
    s.set_background(true, false, true);
    let b = env.session().background().clone();
    assert_eq!(
        (b.tray, b.at_login, b.daily),
        (true, false, true),
        "saved at once"
    );
    s.notified_on(chrono::NaiveDate::from_ymd_opt(2026, 12, 8).unwrap());
    let again = env.session();
    let b = again.background();
    assert_eq!(
        (b.tray, b.at_login, b.daily),
        (true, false, true),
        "kept after a restart"
    );
    assert_eq!(b.notified_on.as_deref(), Some("2026-12-08"));
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.contains("[background]"), "{text}");
}

// scenario: AGENT-09
#[test]
fn agents_changed_from_the_terminal_survive_the_apps_next_save() {
    let env = Env::new();
    let mut s = env.session();
    // `duly agents on` and `allow`, while the app runs.
    let store = ConfigStore::new(env.dir.path().join("config"));
    let mut c = store.load("stamp").0;
    c.agents.enabled = true;
    c.agents.vaults.push(crate::config::AgentVault {
        path: "/vaults/a".into(),
        access: "read".into(),
        ..Default::default()
    });
    store.save(&c).unwrap();
    // The app saves something else, and shows what's on disk.
    s.set_appearance("dark").unwrap();
    let on_disk = store.load("stamp").0;
    assert!(on_disk.agents.enabled);
    assert_eq!(on_disk.agents.vaults.len(), 1);
    assert_eq!(on_disk.appearance.as_deref(), Some("dark"));
    s.reload_agents();
    assert!(s.agents().enabled);
}
