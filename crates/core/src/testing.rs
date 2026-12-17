//! Test helpers shared with other crates' tests (feature `test-support`): a copy of the sample vault.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use crate::vault::{FileVault, Vault};

pub const SENT: &str = "invoices/acme-studio/2026/as-37-2026.toml";

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

pub fn sample() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/vaults/v7-sample"),
        dir.path(),
    );
    // AS-37/2026 gets the series facts a sent invoice has, so the next number is AS-38/2026.
    let sent = dir.path().join(SENT);
    let text = fs::read_to_string(&sent).unwrap()
        + "\n[numbering]\nprefix = \"AS\"\nyear = 2026\nseq = 37\npattern = \"{{prefix}}-{{seq}}/{{year}}\"\n";
    fs::write(&sent, text).unwrap(); // allow-direct-write
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, vault)
}

pub fn day(s: &str) -> chrono::NaiveDate {
    crate::invoices::compute::date(s).unwrap()
}

/// A [`crate::ports::Mailer`] that keeps every email it's given instead of sending it, or
/// refuses them all like a server that answers 550. The SMTP adapter has its own tests.
#[derive(Default)]
pub struct Mailbox {
    pub refuse: bool,
    /// Copies to Sent fail, like an IMAP server that refuses the sign-in.
    pub refuse_copy: bool,
    pub sent: std::sync::Mutex<Vec<(crate::model::EmailAccount, crate::email::outgoing::Outgoing)>>,
    /// Copies saved to Sent: the account's id and the message.
    pub copies: std::sync::Mutex<Vec<(String, Vec<u8>)>>,
}

impl Mailbox {
    pub fn refusing() -> Self {
        Self {
            refuse: true,
            ..Self::default()
        }
    }
    /// What was sent, in order.
    pub fn emails(&self) -> Vec<crate::email::outgoing::Outgoing> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|(_, o)| o.clone())
            .collect()
    }
}

impl crate::ports::Mailer for Mailbox {
    fn send(
        &self,
        account: &crate::model::EmailAccount,
        email: &crate::email::outgoing::Outgoing,
    ) -> crate::vault::Result<crate::ports::Sent> {
        if self.refuse {
            return Err(crate::email::fail(format!(
                "{} refused the email: 550 no such user",
                account.host
            )));
        }
        let mut sent = self.sent.lock().unwrap();
        sent.push((account.clone(), email.clone()));
        let id = format!("<test-{}@example.com>", sent.len());
        Ok(crate::ports::Sent {
            message: format!(
                "Message-ID: {id}\r\nSubject: {}\r\n\r\n{}",
                email.subject, email.text
            )
            .into_bytes(),
            id,
        })
    }

    fn save_copy(
        &self,
        account: &crate::model::EmailAccount,
        message: &[u8],
    ) -> crate::vault::Result<()> {
        if self.refuse_copy {
            return Err(crate::email::fail(format!(
                "{} didn't accept the user name and password for the Sent copy: NO Invalid credentials",
                account.imap_host()
            )));
        }
        self.copies
            .lock()
            .unwrap()
            .push((account.id.clone(), message.to_vec()));
        Ok(())
    }
}
