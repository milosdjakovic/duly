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
