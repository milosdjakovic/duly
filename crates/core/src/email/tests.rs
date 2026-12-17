use std::fs;
use std::path::Path;

use super::accounts::{self, AccountChange};
use super::secrets::{Memory, Secrets};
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

// scenario: MAIL-09
#[test]
fn a_senders_name_never_breaks_the_from_address() {
    assert!(accounts::from(&local(1), Some("Acme \"Studio\"\n<x>")).starts_with("\"Acme  Studio"));
    // A backslash in a name never breaks the address.
    assert!(
        super::outgoing::check_mailbox(&accounts::from(&local(1), Some("Back\\slash\\"))).is_ok()
    );
}

// scenario: MAIL-19
#[test]
fn gmail_saves_its_own_copy_so_its_preset_says_so() {
    let saves: Vec<(String, bool)> = crate::email::accounts::presets()
        .into_iter()
        .map(|p| (p.id, p.saves_sent))
        .collect();
    assert!(saves.contains(&("gmail".into(), true)));
    assert!(
        saves
            .iter()
            .filter(|(id, _)| id != "gmail")
            .all(|(_, s)| !s)
    );
}

// scenario: MAIL-17
#[test]
fn the_imap_server_is_the_smtp_one_unless_named() {
    let a = EmailAccount {
        host: "smtp.example.com".into(),
        ..EmailAccount::default()
    };
    assert_eq!(
        (a.imap_host(), a.imap_port()),
        ("imap.example.com".into(), 993)
    );
    let own = EmailAccount {
        imap_host: Some(" mail.example.com ".into()),
        imap_port: Some(143),
        ..a.clone()
    };
    assert_eq!(
        (own.imap_host(), own.imap_port()),
        ("mail.example.com".into(), 143)
    );
    let plain = EmailAccount {
        host: "127.0.0.1".into(),
        ..EmailAccount::default()
    };
    assert_eq!(plain.imap_host(), "127.0.0.1");
    assert_eq!(a.sent_folder(), None);
}
