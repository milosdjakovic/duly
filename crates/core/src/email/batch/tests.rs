use std::fs;

use super::*;
use crate::email::outgoing::Outgoing;
use crate::email::secrets::Memory;
use crate::invoices::{InvoiceFile, InvoiceSave};
use crate::model::{Line, Period};
use crate::pdf::tests::{NOW, day, sample};
use crate::testing::Mailbox;

const TODAY: &str = "2026-12-08";

fn local_account(dir: &std::path::Path, port: u16) {
    let p = dir.join("vault.toml");
    let text = fs::read_to_string(&p).unwrap()
        + &format!(
            "\n[[email_accounts]]\nid = \"work\"\nname = \"Work\"\nemail = \"billing@example.com\"\nhost = \"127.0.0.1\"\nport = {port}\nsecurity = \"none\"\n"
        );
    fs::write(p, text).unwrap(); // allow-direct-write
}

/// A draft for `client` billing the week from `start` to `end` (no lines with `empty`).
fn draft_for(vault: &Vault, client: &str, start: &str, end: &str, empty: bool) -> InvoiceFile {
    let file = invoices::new_draft(vault, Some(client), NOW, day(TODAY)).unwrap();
    let period = Period {
        start: start.into(),
        end: end.into(),
        ..Default::default()
    };
    let lines = if empty {
        vec![]
    } else {
        vec![Line {
            description: format!("Software Development Services ({start} - {end})"),
            quantity: Some(1.0),
            rate: Some(30000),
            amount: 30000,
            period: Some(period.clone()),
            ..Default::default()
        }]
    };
    let inv = Invoice {
        period: Some(period),
        lines,
        ..file.invoice.clone()
    };
    match invoices::save(vault, &file.path, inv, &file.revision, NOW, day(TODAY)).unwrap() {
        InvoiceSave::Saved { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn week(vault: &Vault, client: &str, start: &str, end: &str) -> InvoiceFile {
    draft_for(vault, client, start, end, false)
}

/// What the app's mailer answers, as the batch takes it.
type Sends = std::result::Result<crate::email::Delivered, String>;

/// The mailer, as the app sends.
fn mail(mailbox: &Mailbox) -> impl Fn(&EmailAccount, &Outgoing) -> Sends + Sync + '_ {
    move |a, e| crate::email::deliver(mailbox, a, e).map_err(|e| e.to_string())
}

fn message() -> EmailMessage {
    EmailMessage {
        to: vec!["accounts@example.co.uk".into()],
        cc: vec![],
        bcc: vec!["audit@example.co.uk".into()],
        subject: "Invoices".into(),
        body: "Hello".into(),
    }
}

fn status(vault: &Vault, path: &str) -> (String, Option<String>) {
    let (inv, _) = load(vault, path).unwrap();
    (inv.status, inv.number)
}

// scenario: SCHED-10
#[test]
fn one_email_carries_every_pdf_and_numbers_follow_the_weeks() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    // Made out of order: the numbers still follow the weeks.
    let c = week(&vault, "example-tech", "2026-11-30", "2026-12-04");
    let a = week(&vault, "example-tech", "2026-11-16", "2026-11-20");
    let b = week(&vault, "example-tech", "2026-11-23", "2026-11-27");
    let paths = vec![c.path, a.path, b.path];

    let e = compose_together(&vault, &Memory::default(), &paths, day(TODAY)).unwrap();
    assert_eq!(e.to, ["accounts@example.co.uk"]);
    assert!(
        e.subject.starts_with("Invoices from ACME STUDIO DOO for "),
        "{}",
        e.subject
    );
    assert!(
        e.body.contains("Attached are the 3 invoices for "),
        "{}",
        e.body
    );

    let secrets = Memory::default();
    let done = send_together(
        &vault,
        dir.path(),
        &secrets,
        &paths,
        &message(),
        &mail(&server),
        NOW,
        day(TODAY),
    )
    .unwrap();
    let numbers: Vec<_> = done.iter().map(|r| r.number.clone().unwrap()).collect();
    assert_eq!(numbers, ["AS-38/2026", "AS-39/2026", "AS-40/2026"]);
    assert!(done.iter().all(|r| r.problem.is_none()), "{done:?}");
    for r in &done {
        assert_eq!(status(&vault, &r.path).0, "sent");
    }
    let (first, _) = load(&vault, &done[0].path).unwrap();
    assert_eq!(first.period.unwrap().start, "2026-11-16");

    let mails = server.emails();
    assert_eq!(mails.len(), 1, "one email");
    for n in ["as-38-2026", "as-39-2026", "as-40-2026"] {
        assert!(
            mails[0].attachments.iter().any(|a| a.name.contains(n)),
            "{n} attached"
        );
    }
    assert_eq!(mails[0].bcc, ["audit@example.co.uk"], "Bcc kept");
}

// scenario: SCHED-11
#[test]
fn one_email_each_from_the_template_and_one_that_cant_go_doesnt_stop_the_others() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    // A client without an email address: its invoice can't go.
    let text = fs::read_to_string(dir.path().join("clients/example-tech.toml"))
        .unwrap()
        .replace("to = [\"accounts@example.co.uk\"]", "");
    fs::write(dir.path().join("clients/no-email.toml"), text).unwrap(); // allow-direct-write
    let b = week(&vault, "example-tech", "2026-11-23", "2026-11-27");
    let lost = week(&vault, "no-email", "2026-11-20", "2026-11-20");
    let a = week(&vault, "example-tech", "2026-11-16", "2026-11-20");
    let secrets = Memory::default();
    let done = send_each(
        &vault,
        dir.path(),
        &secrets,
        &[b.path, lost.path.clone(), a.path],
        &mail(&server),
        NOW,
        day(TODAY),
    )
    .unwrap();
    assert_eq!(done.len(), 3);
    assert_eq!(done[0].number.as_deref(), Some("AS-38/2026"));
    assert_eq!(done[1].path, lost.path);
    assert!(
        done[1]
            .problem
            .as_deref()
            .unwrap()
            .contains("who the email goes to"),
        "{:?}",
        done[1]
    );
    assert_eq!(
        status(&vault, &lost.path),
        ("draft".into(), None),
        "not numbered"
    );
    assert_eq!(done[2].number.as_deref(), Some("AS-39/2026"));
    assert!(done[2].problem.is_none());
    let start = |p: &str| load(&vault, p).unwrap().0.period.unwrap().start;
    assert_eq!(
        start(&done[0].path),
        "2026-11-16",
        "the earliest week gets the first number"
    );
    assert_eq!(start(&done[2].path), "2026-11-23");
    let mails = server.emails();
    assert_eq!(mails.len(), 2);
    let all = |o: &Outgoing| {
        let names: Vec<&str> = o.attachments.iter().map(|a| a.name.as_str()).collect();
        format!("{}\n{}\n{}", o.subject, o.text, names.join("\n"))
    };
    assert!(all(&mails[0]).contains("Invoice AS-38/2026 from ACME STUDIO DOO"));
    assert!(all(&mails[1]).contains("Invoice AS-39/2026 from ACME STUDIO DOO"));
    assert!(!all(&mails[0]).contains("as-39-2026"));
}

#[test]
fn a_batch_that_stops_says_what_became_of_every_draft() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let a = week(&vault, "example-tech", "2026-11-16", "2026-11-20");
    let empty = draft_for(&vault, "example-tech", "2026-11-23", "2026-11-27", true);
    let c = week(&vault, "example-tech", "2026-11-30", "2026-12-04");
    let secrets = Memory::default();
    let rows = send_together(
        &vault,
        dir.path(),
        &secrets,
        &[a.path, empty.path.clone(), c.path.clone()],
        &message(),
        &mail(&server),
        NOW,
        day(TODAY),
    )
    .unwrap();
    assert_eq!(rows.len(), 3, "every chosen draft has a row: {rows:?}");
    assert_eq!(rows[0].number.as_deref(), Some("AS-38/2026"));
    assert!(
        rows[0]
            .problem
            .as_deref()
            .unwrap()
            .starts_with("Numbered, not sent")
    );
    assert_eq!(rows[1].path, empty.path);
    assert!(rows[1].problem.is_some());
    assert_eq!(rows[2].path, c.path);
    assert_eq!(rows[2].problem.as_deref(), Some(NOT_REACHED));
    assert_eq!(status(&vault, &c.path), ("draft".into(), None));
    assert!(server.emails().is_empty(), "no email went");
}

#[test]
fn one_email_is_for_one_client_and_only_drafts() {
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let text = fs::read_to_string(dir.path().join("clients/example-tech.toml")).unwrap();
    fs::write(dir.path().join("clients/other-ltd.toml"), text).unwrap(); // allow-direct-write
    let a = week(&vault, "example-tech", "2026-11-16", "2026-11-20");
    let b = week(&vault, "other-ltd", "2026-11-23", "2026-11-27");
    let paths = vec![a.path.clone(), b.path];
    let err = compose_together(&vault, &Memory::default(), &paths, day(TODAY)).unwrap_err();
    assert!(err.to_string().contains("one client"), "{err}");
    let err = prepare_together(
        &vault,
        dir.path(),
        &Memory::default(),
        &paths,
        &message(),
        NOW,
        day(TODAY),
    )
    .err()
    .unwrap();
    assert!(err.to_string().contains("one client"), "{err}");
    // Nothing was numbered.
    assert_eq!(status(&vault, &a.path), ("draft".into(), None));
}

#[test]
fn a_refused_email_leaves_them_numbered_and_says_so() {
    let refusing = Mailbox::refusing();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let a = week(&vault, "example-tech", "2026-11-16", "2026-11-20");
    let b = week(&vault, "example-tech", "2026-11-23", "2026-11-27");
    let secrets = Memory::default();
    let rows = send_together(
        &vault,
        dir.path(),
        &secrets,
        &[a.path, b.path],
        &message(),
        &mail(&refusing),
        NOW,
        day(TODAY),
    )
    .unwrap();
    assert_eq!(rows.len(), 2);
    for r in &rows {
        assert!(
            r.problem
                .as_deref()
                .unwrap()
                .contains("the email didn't go")
        );
        assert_eq!(status(&vault, &r.path).0, "issued");
        assert!(r.number.is_some());
    }
}
