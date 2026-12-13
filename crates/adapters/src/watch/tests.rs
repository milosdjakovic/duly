use super::*;
use duly_core::vault::VaultStore;
use std::fs;
use std::sync::mpsc::Receiver;

const FAST: Timing = Timing {
    quiet: Duration::from_millis(150),
    longest: Duration::from_secs(1),
    check: Duration::from_millis(200),
};

fn watch(root: &Path) -> (Watch, Receiver<Change>) {
    let (tx, rx) = mpsc::channel();
    let w = start(root, FAST, move |c| {
        let _ = tx.send(c);
    });
    // Native watchers need a moment before they see events, and macOS reports the just-created
    // temp folder late (as the root, ""): let that settle so tests see only their own changes.
    let _ = files(&rx, Duration::from_millis(500));
    (w, rx)
}

/// Every file reported within `wait`, merged over batches.
fn files(rx: &Receiver<Change>, wait: Duration) -> BTreeSet<String> {
    let end = Instant::now() + wait;
    let mut all = BTreeSet::new();
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(Change::Files(f)) => all.extend(f),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    all
}

#[test]
fn relevant_keeps_vault_files_with_forward_slashes() {
    let root = Path::new("/v");
    assert_eq!(
        relevant(root, Path::new("/v/identities/acme/identity.toml")).as_deref(),
        Some("identities/acme/identity.toml")
    );
    assert_eq!(
        relevant(root, Path::new("/v/vault.toml")).as_deref(),
        Some("vault.toml")
    );
}

#[test]
fn the_root_itself_means_the_whole_vault() {
    assert_eq!(
        relevant(Path::new("/v"), Path::new("/v")).as_deref(),
        Some("")
    );
}

#[test]
fn relevant_drops_hidden_temp_backup_outside_and_root() {
    let root = Path::new("/v");
    for p in [
        "/v/.duly/trash/x/identity.toml",
        "/v/.git/index",
        "/v/clients/.DS_Store",
        "/v/clients/acme.toml.123-4.tmp",
        "/v/clients/acme.toml~",
        "/elsewhere/clients/acme.toml",
        "/v/../v2/a.toml",
    ] {
        assert_eq!(relevant(root, Path::new(p)), None, "{p}");
    }
}

// scenario: VAULT-10
#[test]
fn an_outside_change_is_reported_once_settled() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("identities/acme")).unwrap();
    let (_w, rx) = watch(dir.path());
    fs::write(
        dir.path().join("identities/acme/identity.toml"),
        "name = \"A\"\n",
    )
    .unwrap();
    let got = files(&rx, Duration::from_secs(2));
    assert!(got.contains("identities/acme/identity.toml"), "{got:?}");
}

#[test]
fn a_burst_arrives_in_few_batches_and_hidden_files_are_dropped() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("clients")).unwrap();
    fs::create_dir_all(dir.path().join(".duly")).unwrap();
    let (_w, rx) = watch(dir.path());
    for i in 0..50 {
        fs::write(dir.path().join(format!("clients/c{i}.toml")), "x").unwrap();
        fs::write(dir.path().join(format!(".duly/n{i}")), "x").unwrap();
    }
    let end = Instant::now() + Duration::from_secs(2);
    let mut batches = 0;
    let mut all = BTreeSet::new();
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        if let Ok(Change::Files(f)) = rx.recv_timeout(left) {
            batches += 1;
            all.extend(f);
        }
    }
    assert!((1..=3).contains(&batches), "{batches} batches");
    // Every file; the folder itself may be reported too (macOS delivers its creation late).
    let files: Vec<_> = all.iter().filter(|f| f.ends_with(".toml")).collect();
    assert_eq!(files.len(), 50, "{all:?}");
    assert!(
        all.iter()
            .all(|f| f == "clients" || f.starts_with("clients/")),
        "{all:?}"
    );
}

#[test]
fn an_atomic_write_reports_the_file_not_its_temp() {
    let dir = tempfile::tempdir().unwrap();
    let (_w, rx) = watch(dir.path());
    duly_core::vault::FileVault::open(dir.path())
        .unwrap()
        .write(
            &duly_core::vault::VaultPath::new("vault.toml").unwrap(),
            "x = 1\n",
        )
        .unwrap();
    let got = files(&rx, Duration::from_secs(2));
    // The file, never its temp. Under load macOS may also report the root ("": reload all).
    let got: Vec<_> = got.into_iter().filter(|p| !p.is_empty()).collect();
    assert_eq!(got, vec!["vault.toml"]);
}

// scenario: VAULT-16
#[test]
fn the_folder_going_away_and_coming_back_is_reported() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("vault");
    fs::create_dir(&root).unwrap();
    let (_w, rx) = watch(&root);
    let moved = parent.path().join("elsewhere");
    fs::rename(&root, &moved).unwrap();
    let wait = |want: bool| {
        let end = Instant::now() + Duration::from_secs(3);
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            if let Ok(Change::Reachable(r)) = rx.recv_timeout(left) {
                return r == want;
            }
        }
        false
    };
    assert!(wait(false), "gone not reported");
    fs::rename(&moved, &root).unwrap();
    assert!(wait(true), "back not reported");
}

#[test]
fn dropping_the_watch_stops_reports() {
    let dir = tempfile::tempdir().unwrap();
    let (w, rx) = watch(dir.path());
    drop(w);
    thread::sleep(Duration::from_millis(100));
    fs::write(dir.path().join("vault.toml"), "x").unwrap();
    // The channel closes once the thread has ended: no batch, then disconnected.
    let end = Instant::now() + Duration::from_secs(2);
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(Change::Files(f)) => panic!("reported after drop: {f:?}"),
            Ok(_) => {}
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => assert!(Instant::now() < end, "thread still running"),
        }
    }
}

// scenario: VAULT-16
#[test]
fn a_vault_folder_missing_at_start_is_watched_once_it_appears() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("vault");
    let (_w, rx) = watch(&root);
    fs::create_dir(&root).unwrap();
    let end = Instant::now() + Duration::from_secs(3);
    let mut back = false;
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(Change::Reachable(true)) => {
                back = true;
                break;
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    assert!(back, "the folder appearing wasn't reported");
    thread::sleep(Duration::from_millis(300));
    fs::write(root.join("vault.toml"), "x").unwrap();
    let got = files(&rx, Duration::from_secs(2));
    assert!(got.contains("vault.toml"), "{got:?}");
}

#[test]
fn coming_back_reloads_everything() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("vault");
    fs::create_dir(&root).unwrap();
    let (_w, rx) = watch(&root);
    let moved = parent.path().join("elsewhere");
    fs::rename(&root, &moved).unwrap();
    thread::sleep(Duration::from_millis(500));
    fs::write(moved.join("vault.toml"), "changed while away").unwrap();
    fs::rename(&moved, &root).unwrap();
    let got = files(&rx, Duration::from_secs(2));
    // Changes made while away were never seen: "" asks every screen to reload.
    assert!(got.contains(""), "{got:?}");
}
