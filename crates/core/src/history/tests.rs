use super::*;

#[test]
fn many_changes_list_the_first_two_and_count_the_rest() {
    let lines: Vec<String> = (1..=5).map(|i| format!("Client c{i} created")).collect();
    let m = message(&lines, false);
    assert!(
        m.starts_with("Client c1 created; Client c2 created; and 3 more changes\n\n"),
        "{m}"
    );
    assert!(m.ends_with("Client c5 created"));
    assert_eq!(
        message(&lines[..3], true),
        "Changed outside the app: Client c1 created; Client c2 created; Client c3 created"
    );
    assert_eq!(
        describe("vault.toml", ChangeKind::Changed, None),
        "Vault settings changed"
    );
    assert_eq!(
        describe("drafts/2026-12-09-acme.toml", ChangeKind::Deleted, None),
        "Draft 2026-12-09-acme deleted"
    );
    assert_eq!(
        describe(
            "invoices/acme/2026/x.toml",
            ChangeKind::Created,
            Some("number = \"AS-1/2026\"")
        ),
        "Invoice AS-1/2026 created"
    );
    assert_eq!(
        describe(
            "invoices/acme/2026/x.toml",
            ChangeKind::Created,
            Some("status = \"draft\"")
        ),
        "Invoice x created"
    );
    assert_eq!(
        describe("templates/invoice.typ", ChangeKind::Changed, None),
        "templates/invoice.typ changed"
    );
}

// scenario: HIST-05
#[test]
fn the_push_result_reads_in_words_with_the_time_to_the_minute() {
    let at = "2026-12-09T23:24:01+01:00";
    assert_eq!(pushed_text(&Ok(()), at), "Pushed 2026-12-09 23:24");
    assert_eq!(
        pushed_text(&Err("Permission denied".into()), at),
        "The last push failed: Permission denied"
    );
}

/// A history that keeps what it's asked, to test the core's rules on any adapter.
#[derive(Default)]
struct Kept {
    off: bool,
    pending: std::sync::Mutex<Vec<FileChange>>,
    recorded: std::sync::Mutex<Vec<String>>,
    pushes: std::sync::Mutex<Vec<String>>,
    refuse_push: bool,
}

impl History for Kept {
    fn kept(&self) -> bool {
        !self.off
    }
    fn start(&self, _: &str, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn delete(&self) -> Result<(), String> {
        Ok(())
    }
    fn record(
        &self,
        _: &str,
        message: &dyn Fn(&[FileChange]) -> String,
    ) -> Result<Option<String>, String> {
        let changes = std::mem::take(&mut *self.pending.lock().unwrap());
        if changes.is_empty() {
            return Ok(None);
        }
        let m = message(&changes);
        self.recorded.lock().unwrap().push(m.clone());
        Ok(Some(m))
    }
    fn log(&self, _: usize) -> Result<Vec<VaultChange>, String> {
        Ok(vec![])
    }
    fn file_at(&self, _: &str, _: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn can_publish(&self) -> bool {
        true
    }
    fn publish(&self, remote: &str) -> Result<(), String> {
        self.pushes.lock().unwrap().push(remote.into());
        if self.refuse_push {
            Err("rejected".into())
        } else {
            Ok(())
        }
    }
}

fn changed(h: &Kept, path: &str) {
    h.pending.lock().unwrap().push(FileChange {
        path: path.into(),
        kind: ChangeKind::Created,
        text: Some("name = \"Example\"\n".into()),
    });
}

#[test]
fn after_a_change_it_records_once_and_pushes_only_what_it_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let vault = dir.path();
    let pushing = crate::config::HistoryConfig {
        remote: Some("git@example.com:me/vault.git".into()),
        push_after: true,
        ..Default::default()
    };
    // Not kept: nothing recorded, nothing pushed.
    let off = Kept {
        off: true,
        ..Default::default()
    };
    changed(&off, "clients/example.toml");
    assert_eq!(
        after_change(&off, vault, &pushing, "2026-12-14T10:00:00+01:00", None),
        Ok(None)
    );
    assert!(off.recorded.lock().unwrap().is_empty() && off.pushes.lock().unwrap().is_empty());

    // Nothing changed: no push.
    let h = Kept::default();
    assert_eq!(
        after_change(&h, vault, &pushing, "2026-12-14T10:00:00+01:00", None),
        Ok(None)
    );
    assert!(h.pushes.lock().unwrap().is_empty());

    // One change: one record, one push, its result kept for Settings.
    changed(&h, "clients/example.toml");
    let made = after_change(&h, vault, &pushing, "2026-12-14T10:05:00+01:00", None).unwrap();
    assert!(made.is_some());
    assert_eq!(h.recorded.lock().unwrap().len(), 1);
    assert_eq!(*h.pushes.lock().unwrap(), ["git@example.com:me/vault.git"]);
    assert!(pushed(&vault.display().to_string()).is_some_and(|p| p.contains("10:05")));

    // Without push_after, or without a remote: recorded, not pushed.
    changed(&h, "clients/other.toml");
    let quiet = crate::config::HistoryConfig {
        push_after: false,
        ..pushing.clone()
    };
    assert!(
        after_change(&h, vault, &quiet, "2026-12-14T10:06:00+01:00", None)
            .unwrap()
            .is_some()
    );
    assert_eq!(h.pushes.lock().unwrap().len(), 1);

    // A step someone took is worded with its head.
    changed(&h, "invoices/acme-studio/2026/as-1-2026.toml");
    let made = after_change(
        &h,
        vault,
        &quiet,
        "2026-12-14T10:07:00+01:00",
        Some("Agent: Imported 1 invoice"),
    )
    .unwrap();
    assert_eq!(made.as_deref(), Some("Agent: Imported 1 invoice"));
    assert!(h.recorded.lock().unwrap()[2].starts_with("Agent: Imported 1 invoice\n\n"));

    // A refused push is still recorded, and Settings says so.
    let refusing = Kept {
        refuse_push: true,
        ..Default::default()
    };
    let other = tempfile::tempdir().unwrap();
    changed(&refusing, "clients/example.toml");
    assert!(
        after_change(
            &refusing,
            other.path(),
            &pushing,
            "2026-12-14T10:08:00+01:00",
            None
        )
        .unwrap()
        .is_some()
    );
    let said = pushed(&other.path().display().to_string()).unwrap();
    assert!(!said.contains("Pushed"), "{said}");
}
