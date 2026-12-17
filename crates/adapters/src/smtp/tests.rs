//! The SMTP adapter against a small server on this computer: what goes over the wire.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use duly_core::email::accounts::test_email;
use duly_core::email::outgoing::{Outgoing, Part};
use duly_core::email::secrets::key;
use duly_core::model::EmailAccount;
use duly_core::ports::{Mailer, Secrets};
use duly_core::vault::Result;

use super::*;
use crate::testserver;

/// Passwords in memory.
#[derive(Default, Clone)]
struct Memory(Arc<Mutex<BTreeMap<String, String>>>);

impl Secrets for Memory {
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        self.0
            .lock()
            .unwrap()
            .insert(key.to_owned(), secret.to_owned());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<()> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}

fn local(port: u16) -> EmailAccount {
    EmailAccount {
        name: "Work".into(),
        email: "billing@example.com".into(),
        host: "127.0.0.1".into(),
        port,
        security: "none".into(),
        ..EmailAccount::default()
    }
}

// scenario: MAIL-02
#[test]
fn a_test_email_reaches_the_server_signed_in() {
    let server = testserver::start(false);
    let secrets = Memory::default();
    let account = local(server.port);
    secrets.set(&key(&account), "secret").unwrap();
    SmtpMailer {
        secrets: Box::new(secrets.clone()),
    }
    .send(&account, &test_email(&account))
    .unwrap();
    let mails = server.mails.lock().unwrap();
    assert_eq!(mails.len(), 1);
    assert!(mails[0].to[0].contains("billing@example.com"));
    assert!(mails[0].from.contains("billing@example.com"));
    assert!(mails[0].auth.is_some(), "signed in");
    assert!(mails[0].data.contains("Subject: Test email from Duly"));

    // A server that refuses says why, and the password isn't in it.
    let refusing = testserver::start(true);
    let account = local(refusing.port);
    secrets.set(&key(&account), "secret").unwrap();
    let e = SmtpMailer {
        secrets: Box::new(secrets.clone()),
    }
    .send(&account, &test_email(&account))
    .unwrap_err()
    .to_string();
    assert!(e.contains("refused") && e.contains("550"), "{e}");
    assert!(!e.contains("secret"));
}

#[test]
fn without_a_saved_password_it_says_so() {
    let secrets = Memory::default();
    let mut account = local(25);
    account.security = "starttls".into();
    let e = SmtpMailer {
        secrets: Box::new(secrets.clone()),
    }
    .send(&account, &test_email(&account))
    .unwrap_err()
    .to_string();
    assert!(e.contains("no password saved"), "{e}");
}

// scenario: MAIL-09
#[test]
fn a_newline_never_reaches_a_header() {
    let o = Outgoing {
        from: "billing@example.com".into(),
        to: vec!["a@example.com".into()],
        subject: "Invoice 1\r\nBcc: evil@example.com".into(),
        text: "x".into(),
        ..Outgoing::default()
    };
    let (m, _) = build(&o).unwrap();
    let raw = String::from_utf8(m.formatted()).unwrap();
    assert!(!raw.contains("\r\nBcc: evil"), "{raw}");
    let bad = Outgoing {
        to: vec!["a@example.com\r\nBcc: evil@example.com".into()],
        ..o
    };
    assert!(build(&bad).is_err());
    // A backslash in a name never breaks the address.
    let from = duly_core::email::accounts::from(&local(1), Some("Back\\slash\\"));
    assert!(mailbox(&from).is_ok());
}

fn invoice_email() -> Outgoing {
    let pdf = Part {
        name: "as-38-2026.pdf".into(),
        content_type: "application/pdf".into(),
        bytes: b"%PDF-1.7 test".to_vec(),
    };
    let logo = Part {
        name: "logo".into(),
        content_type: "image/png".into(),
        bytes: b"\x89PNG\r\n\x1a\n fake".to_vec(),
    };
    Outgoing {
        from: "\"Acme Studio\" <billing@example.com>".into(),
        to: vec!["accounts@example.co.uk".into()],
        cc: vec!["boss@example.co.uk".into()],
        bcc: vec!["audit@example.co.uk".into()],
        subject: "Invoice AS-38/2026".into(),
        text: "Hello".into(),
        html: Some("<p>Hello</p><img src=\"cid:logo\">".into()),
        inline: vec![logo],
        attachments: vec![pdf],
    }
}

// scenario: MAIL-10
#[test]
fn a_built_email_has_its_logo_inline_its_pdf_attached_and_no_bcc_header() {
    let (m, id) = build(&invoice_email()).unwrap();
    let raw = String::from_utf8_lossy(&m.formatted()).into_owned();
    assert!(raw.contains("Content-ID: <logo>"), "{raw}");
    assert!(raw.contains("filename=\"as-38-2026.pdf\""));
    assert!(raw.contains("Cc: boss@example.co.uk"));
    assert!(!raw.contains("Bcc:"), "Bcc stays out of the headers");
    assert!(raw.contains("Content-Type: text/html") && raw.contains("Content-Type: text/plain"));
    assert!(id.starts_with('<') && id.ends_with("@example.com>"), "{id}");
}

// scenario: MAIL-05
#[test]
fn an_email_goes_to_everyone_with_this_computers_name_kept_private() {
    let server = testserver::start(false);
    let secrets = Memory::default();
    let id = SmtpMailer {
        secrets: Box::new(secrets),
    }
    .send(&local(server.port), &invoice_email())
    .unwrap();
    let mails = server.mails.lock().unwrap();
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to.len(), 3, "to, cc and bcc");
    // This computer's name stays private: not in the greeting, not in the Message-ID.
    assert_eq!(mails[0].hello, "EHLO [127.0.0.1]");
    assert!(id.id.ends_with("@example.com>"), "{}", id.id);
    let raw = String::from_utf8(id.message).unwrap();
    assert!(
        raw.contains(&format!("Message-ID: {}", id.id)),
        "the message as it went"
    );
    assert!(
        mails[0].data.contains("@example.com>\r\n"),
        "the header too"
    );
    // scenario: MAIL-07
    assert!(
        mails[0]
            .to
            .iter()
            .any(|r| r.contains("audit@example.co.uk"))
    );
    assert!(
        !mails[0].data.contains("audit@example.co.uk"),
        "a Bcc isn't in the headers"
    );
    assert!(
        mails[0].from.contains("billing@example.com"),
        "{}",
        mails[0].from
    );
    assert!(mails[0].data.contains("filename=\"as-38-2026.pdf\""));
}

/// The core checks addresses itself (`check_mailbox`, `is_address`), before an invoice is
/// numbered; this adapter parses them only when it sends. So whatever the core accepts, the mail
/// library must accept too, or a number is used up by an email that can't go. On the usual
/// addresses they agree both ways; on odd ones the core may refuse more, never less.
#[test]
fn the_cores_address_rules_agree_with_the_mail_library() {
    use duly_core::email::outgoing::{check_mailbox, is_address};
    let usual = [
        "a@example.com",
        "A.User@Example.COM",
        "first.last@example.co.uk",
        "x+tag@sub.example.com",
        "o'brien@example.ie",
        "user_name-1@example-shop.com",
        "user@bücher.de",
        "jos\u{e9}@example.com",
        "jose\u{301}@example.com",
        "x@a\u{301}.com",
        "a@b_c.example",
        "\"quoted name\"@example.com",
        "a@[127.0.0.1]",
        "nobody",
        "@example.com",
        "a@",
        "a@@example.com",
        "a b@example.com",
        "a..b@example.com",
        ".a@example.com",
        "a.@example.com",
        "a@-example.com",
        "a@example..com",
        "a@exa mple.com",
        "a,b@example.com",
        "a<b@example.com",
        "\"\"@example.com",
    ];
    let odd = [
        "a@[]",
        "a@exa\u{200b}mple.com",
        "a@[::1]",
        "a@[1.2.3]",
        "\"a\\\"b\"@example.com",
    ];
    for c in usual {
        assert_eq!(is_address(c), c.parse::<lettre::Address>().is_ok(), "{c}");
    }
    for c in odd {
        assert!(
            !is_address(c) || c.parse::<lettre::Address>().is_ok(),
            "the core accepts {c}"
        );
    }
    let usual = [
        "Jane Doe <jane@example.com>",
        "\"Acme Studio\" <billing@example.com>",
        "\"Back\\\\slash\\\\\" <billing@example.com>",
        "\"Doe, Jane\" <jane@example.com>",
        "Doe, Jane <jane@example.com>",
        "Jane \"J\" Doe <jane@example.com>",
        "Jane (Work) <jane@example.com>",
        "Jane [Acme] <jane@example.com>",
        "Jane \\ Doe <jane@example.com>",
        "J. R. Doe <jane@example.com>",
        "Zoë Ångström <zoe@example.com>",
        "< jane@example.com >",
        "<jane@example.com>",
        "jane@example.com",
        "Jane <nobody>",
        "Jane <jane@example.com",
        "Jane jane@example.com",
        "Jane <jane@example.com> <x@example.com>",
        "Jane: <jane@example.com>",
        "Jane; <jane@example.com>",
    ];
    for c in usual {
        assert!(
            check_mailbox(c).is_err() || mailbox(c).is_ok(),
            "the core accepts {c}"
        );
    }
    for c in [
        "Jane Doe <jane@example.com>",
        "\"Doe, Jane\" <jane@example.com>",
        "Zoë Ångström <zoe@example.com>",
        "<jane@example.com>",
        "jane@example.com",
        "Jane <nobody>",
        "Jane \"J\" Doe <jane@example.com>",
        "J. R. Doe <jane@example.com>",
    ] {
        assert_eq!(check_mailbox(c).is_ok(), mailbox(c).is_ok(), "{c}");
    }
}
