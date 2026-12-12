use std::fs;
use std::path::Path;

use super::accounts::{self, AccountChange};
use super::secrets::{Memory, Secrets, key};
use super::smtp::{self, Outgoing};
use super::testserver;
use crate::model::EmailAccount;
use crate::pdf::tests::sample;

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

fn rev(vault: &crate::vault::Vault, secrets: &dyn Secrets) -> String {
    accounts::load(vault, secrets).unwrap().revision
}

/// Every file in the vault, as text where it is text.
fn vault_text(dir: &Path) -> String {
    let mut out = String::new();
    for e in fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            out += &vault_text(&e.path());
        } else {
            out += &String::from_utf8_lossy(&fs::read(e.path()).unwrap());
        }
    }
    out
}

// scenario: MAIL-01
#[test]
fn an_accounts_password_is_in_the_keychain_never_the_vault() {
    let (dir, vault) = sample();
    let secrets = Memory::default();
    let gmail = EmailAccount {
        name: "Work Gmail".into(),
        email: "me@example.com".into(),
        host: "SMTP.gmail.com ".into(),
        port: 587,
        security: "starttls".into(),
        ..EmailAccount::default()
    };
    let r = rev(&vault, &secrets);
    let done = accounts::save(
        &vault,
        &secrets,
        None,
        gmail,
        Some(" abcd efgh ijkl mnop "),
        &r,
    )
    .unwrap();
    let AccountChange::Done { id, .. } = done else {
        panic!()
    };
    assert_eq!(id, "work-gmail");

    let text = fs::read_to_string(dir.path().join("vault.toml")).unwrap();
    assert!(
        text.contains("[[email_accounts]]") && text.contains("host = \"smtp.gmail.com\""),
        "{text}"
    );
    assert!(!vault_text(dir.path()).contains("abcd efgh"));
    assert_eq!(
        secrets
            .get("me@example.com@smtp.gmail.com")
            .unwrap()
            .as_deref(),
        Some(" abcd efgh ijkl mnop "),
        "kept exactly as typed"
    );
    let state = accounts::load(&vault, &secrets).unwrap();
    assert!(state.accounts[0].has_password);

    // A new sign-in name: the password follows it, the old entry goes.
    let mut changed = state.accounts[0].account.clone();
    changed.username = Some("other@example.com".into());
    accounts::save(
        &vault,
        &secrets,
        Some("work-gmail"),
        changed,
        None,
        &state.revision,
    )
    .unwrap();
    assert_eq!(
        secrets
            .get("other@example.com@smtp.gmail.com")
            .unwrap()
            .as_deref(),
        Some(" abcd efgh ijkl mnop ")
    );
    assert_eq!(secrets.get("me@example.com@smtp.gmail.com").unwrap(), None);

    // Deleting takes the password with it.
    accounts::delete(&vault, &secrets, "work-gmail", &rev(&vault, &secrets)).unwrap();
    assert!(secrets.0.lock().unwrap().is_empty());
    assert!(
        accounts::load(&vault, &secrets)
            .unwrap()
            .accounts
            .is_empty()
    );
}

#[test]
fn an_account_is_checked_before_it_is_saved() {
    let (_dir, vault) = sample();
    let secrets = Memory::default();
    let r = rev(&vault, &secrets);
    let save = |a: EmailAccount| {
        accounts::save(&vault, &secrets, None, a, None, &r)
            .unwrap_err()
            .to_string()
    };
    let ok = local(25);
    assert!(
        save(EmailAccount {
            email: "nope".into(),
            ..ok.clone()
        })
        .contains("isn't an email address")
    );
    assert!(
        save(EmailAccount {
            host: "".into(),
            ..ok.clone()
        })
        .contains("server's name")
    );
    assert!(
        save(EmailAccount {
            host: "smtp.example.com".into(),
            ..ok.clone()
        })
        .contains("only for a server on this computer")
    );
    // A stale revision changes nothing.
    assert_eq!(
        accounts::save(&vault, &secrets, None, ok, None, "old").unwrap(),
        AccountChange::ChangedOnDisk
    );
}

// scenario: MAIL-02
#[test]
fn a_test_email_reaches_the_server_signed_in() {
    let server = testserver::start(false);
    let secrets = Memory::default();
    let account = local(server.port);
    secrets.set(&key(&account), "secret").unwrap();
    accounts::send(&account, &secrets, &accounts::test_email(&account)).unwrap();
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
    let e = accounts::send(&account, &secrets, &accounts::test_email(&account))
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
    let e = accounts::send(&account, &secrets, &accounts::test_email(&account))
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
    let (m, _) = smtp::build(&o).unwrap();
    let raw = String::from_utf8(m.formatted()).unwrap();
    assert!(!raw.contains("\r\nBcc: evil"), "{raw}");
    let bad = Outgoing {
        to: vec!["a@example.com\r\nBcc: evil@example.com".into()],
        ..o
    };
    assert!(smtp::build(&bad).is_err());
    assert!(accounts::from(&local(1), Some("Acme \"Studio\"\n<x>")).starts_with("\"Acme  Studio"));
    // A backslash in a name never breaks the address.
    assert!(smtp::mailbox(&accounts::from(&local(1), Some("Back\\slash\\"))).is_ok());
    // A backslash in a name never breaks the address.
    assert!(smtp::mailbox(&accounts::from(&local(1), Some("Back\\slash\\"))).is_ok());
}
