//! The IMAP copy against a small server on this computer: what goes over the wire.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use duly_core::model::EmailAccount;

use super::*;
use crate::testserver::start_imap;

const MESSAGE: &[u8] = b"Subject: Invoice AS-1\nMessage-ID: <x@example.com>\n\nHello\n";

fn local(port: u16) -> EmailAccount {
    EmailAccount {
        email: "billing@example.com".into(),
        host: "127.0.0.1".into(),
        security: "none".into(),
        save_to_sent: true,
        imap_port: Some(port),
        ..EmailAccount::default()
    }
}

// scenario: MAIL-17
#[test]
fn the_copy_goes_to_the_folder_the_server_marks_as_sent_read() {
    let server = start_imap(
        &[("INBOX", false), ("Poslato", true), ("Sent", false)],
        false,
    );
    save_copy(&local(server.port), Some("se\"cret"), MESSAGE).unwrap();
    let got = server.appended.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    assert_eq!(
        got[0].folder, "Poslato",
        "the \\Sent folder wins over a name"
    );
    assert_eq!(got[0].flags, "\\Seen");
    assert_eq!(
        got[0].message,
        b"Subject: Invoice AS-1\r\nMessage-ID: <x@example.com>\r\n\r\nHello\r\n"
    );
    assert!(
        got[0]
            .login
            .ends_with("LOGIN \"billing@example.com\" \"se\\\"cret\""),
        "{}",
        got[0].login
    );
}

// scenario: MAIL-17
#[test]
fn without_a_marked_folder_a_usual_name_and_a_named_folder_wins() {
    let server = start_imap(
        &[("INBOX", false), ("Sent Items", false), ("Mine", false)],
        false,
    );
    let account = local(server.port);
    save_copy(&account, Some("p"), MESSAGE).unwrap();
    let named = EmailAccount {
        sent_folder: Some("Mine".into()),
        ..account
    };
    save_copy(&named, Some("p"), MESSAGE).unwrap();
    let folders: Vec<String> = server
        .appended
        .lock()
        .unwrap()
        .iter()
        .map(|a| a.folder.clone())
        .collect();
    assert_eq!(folders, ["Sent Items", "Mine"]);
}

// scenario: MAIL-18
#[test]
fn a_copy_that_cant_be_saved_says_why_without_the_password() {
    let none = start_imap(&[("INBOX", false)], false);
    let e = save_copy(&local(none.port), Some("p"), MESSAGE)
        .unwrap_err()
        .to_string();
    assert!(e.contains("no Sent folder"), "{e}");

    let refusing = start_imap(&[("Sent", true)], true);
    let e = save_copy(&local(refusing.port), Some("hunter2"), MESSAGE)
        .unwrap_err()
        .to_string();
    assert!(
        e.contains("didn't accept the user name and password"),
        "{e}"
    );
    assert!(e.contains("Invalid credentials"), "the server's words: {e}");
    assert!(!e.contains("hunter2"), "{e}");

    let missing = EmailAccount {
        sent_folder: Some("Gone".into()),
        ..local(none.port)
    };
    let e = save_copy(&missing, Some("p"), MESSAGE)
        .unwrap_err()
        .to_string();
    assert!(e.contains("Gone") && e.contains("No such folder"), "{e}");
    assert!(none.appended.lock().unwrap().is_empty());
}

#[test]
fn a_folder_list_line_reads_its_name_and_sent_mark() {
    assert_eq!(
        list_entry(r#"* LIST (\HasNoChildren \Sent) "/" "Sent Items""#),
        Some(("Sent Items".into(), true))
    );
    assert_eq!(
        list_entry(r#"* LIST (\HasNoChildren) "." INBOX.Sent"#),
        Some(("INBOX.Sent".into(), false))
    );
    assert_eq!(
        list_entry(r#"* LIST (\Noselect) NIL "[Gmail]""#),
        Some(("[Gmail]".into(), false))
    );
    assert_eq!(list_entry("* FLAGS (\\Seen)"), None);
}
