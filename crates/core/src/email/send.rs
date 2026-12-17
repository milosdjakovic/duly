//! Sending an invoice by email (decision 0025): number → PDF saved → email → marked sent. The
//! steps that touch the vault are here; the email itself goes between them, off the vault lock.

use std::path::Path;

use chrono::NaiveDate;

use super::fail;
use super::invoice::{self, EmailMessage};
use super::outgoing::{self, Outgoing, Part};
use super::secrets::{Secrets, key};
use crate::invoices::{self, InvoiceSave, IssueResult, Loaded};
use crate::model::{EmailAccount, Invoice};
use crate::numbering::FirstNumber;
use crate::records::revision;
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// Everything is ready: the invoice is numbered, its PDF saved, the email built.
pub struct Ready {
    pub path: String,
    pub account: EmailAccount,
    pub email: Outgoing,
    /// Where the PDF was saved, for the history.
    pub pdf: String,
}

pub enum Prepared {
    Go(Box<Ready>),
    /// Nothing to send now: a question, a problem, or numbered but not sent.
    Stop(IssueResult),
}

fn load(vault: &Vault, path: &str) -> Result<Invoice> {
    vault
        .load::<Invoice>(&VaultPath::new(path)?)?
        .ok_or_else(|| VaultError::NotFound {
            path: path.to_owned(),
        })
}

/// The invoice at `path`, numbered but not sent, with why.
pub fn not_sent(
    vault: &Vault,
    path: &str,
    today: NaiveDate,
    message: String,
) -> Result<IssueResult> {
    Ok(IssueResult::NotSent {
        file: Box::new(invoices::load(vault, path, today)?),
        message,
    })
}

/// Checks the email and account, gives a draft its number, saves the PDF and builds the email.
/// `expected`: the number the email was written with; a different one stops before sending.
#[allow(clippy::too_many_arguments)]
pub fn prepare(
    vault: &Vault,
    vault_dir: &Path,
    secrets: &dyn Secrets,
    path: &str,
    base: &str,
    first: Option<&FirstNumber>,
    expected: Option<&str>,
    message: &EmailMessage,
    now: &str,
    today: NaiveDate,
) -> Result<Prepared> {
    // Whatever can stop the email is checked before a number is given.
    let inv = load(vault, path)?;
    let account = checked(vault, secrets, &inv, message)?;
    let (path, _) = match invoices::numbered_for_send(vault, path, base, first, now, today)? {
        Ok(at) => at,
        Err(stop) => return Ok(Prepared::Stop(stop)),
    };
    let numbered = load(vault, &path)?;
    let number = numbered.number.clone().unwrap_or_default();
    if expected.map(str::trim) != Some(number.as_str()) {
        return Ok(Prepared::Stop(not_sent(
            vault,
            &path,
            today,
            format!(
                "It got the number {number}, which the email didn't have yet. Check the email and send it again."
            ),
        )?));
    }
    let (saved, pdf) = match pdf_for(vault, vault_dir, &numbered, today) {
        Ok(x) => x,
        Err(e) => {
            return Ok(Prepared::Stop(not_sent(
                vault,
                &path,
                today,
                format!("It has its number, but its PDF couldn't be saved, so no email went: {e}"),
            )?));
        }
    };
    let email = invoice::outgoing(vault, &numbered, &account, message, vec![pdf])?;
    Ok(Prepared::Go(Box::new(Ready {
        path,
        account,
        email,
        pdf: saved,
    })))
}

/// The account `inv` goes from, once the message can go: an account with its password, and
/// addresses that are addresses.
pub fn checked(
    vault: &Vault,
    secrets: &dyn Secrets,
    inv: &Invoice,
    message: &EmailMessage,
) -> Result<EmailAccount> {
    let Some(account) = invoice::account(&Loaded::read(vault, inv)?)? else {
        return Err(fail(
            "There is no email account: add one in Settings, Email, or prepare the email yourself.",
        ));
    };
    if account.security != "none" && secrets.get(&key(&account))?.is_none() {
        return Err(fail(format!(
            "The account \"{}\" has no password saved on this computer: add it in Settings, Email.",
            account.name
        )));
    }
    if message.to.iter().all(|t| t.trim().is_empty()) {
        return Err(fail("Add who the email goes to."));
    }
    for a in message.to.iter().chain(&message.cc).chain(&message.bcc) {
        if !a.trim().is_empty() {
            outgoing::check_mailbox(a)?;
        }
    }
    Ok(account)
}

/// Saves `numbered`'s PDF in the vault and reads that very file back as the attachment.
pub fn pdf_for(
    vault: &Vault,
    vault_dir: &Path,
    numbered: &Invoice,
    today: NaiveDate,
) -> std::result::Result<(String, Part), String> {
    let saved = crate::pdf::invoice::save_on_send(vault, vault_dir, numbered, today)
        .map_err(|e| e.to_string())?;
    let bytes = std::fs::read(vault_dir.join(&saved)).map_err(|e| e.to_string())?;
    let name = crate::pdf::invoice::file_name(numbered, None);
    Ok((
        saved,
        Part {
            name,
            content_type: "application/pdf".into(),
            bytes,
        },
    ))
}

/// What the history says about the email.
pub(crate) fn detail(email: &Outgoing, id: &str) -> String {
    let list = |l: &[String]| {
        l.iter()
            .map(|a| a.trim())
            .filter(|a| !a.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut parts = vec![format!("To {}", list(&email.to))];
    if !list(&email.cc).is_empty() {
        parts.push(format!("Cc {}", list(&email.cc)));
    }
    if !list(&email.bcc).is_empty() {
        parts.push(format!("Bcc {}", list(&email.bcc)));
    }
    if !id.is_empty() {
        parts.push(format!("Message-ID {id}"));
    }
    parts.join("; ")
}

/// After the server took the email: marks the invoice sent. The email can't be taken back, so a
/// change on disk meanwhile is read again and the record written anyway.
/// `r` as the screen gets it once the copy to Sent was tried: sent without a copy when it failed.
pub fn with_copy(r: IssueResult, copy_problem: Option<String>) -> IssueResult {
    match (r, copy_problem) {
        (IssueResult::Issued { file }, Some(message)) => IssueResult::SentNoCopy { file, message },
        (r, _) => r,
    }
}

pub fn record(
    vault: &Vault,
    ready: &Ready,
    message_id: &str,
    now: &str,
    today: NaiveDate,
) -> Result<IssueResult> {
    record_one(
        vault,
        &ready.path,
        &ready.pdf,
        &ready.email,
        message_id,
        now,
        today,
    )
}

/// `record` for the invoice at `path`, whose PDF is `pdf`, sent in `email`.
pub fn record_one(
    vault: &Vault,
    path: &str,
    pdf: &str,
    email: &Outgoing,
    message_id: &str,
    now: &str,
    today: NaiveDate,
) -> Result<IssueResult> {
    let p = VaultPath::new(path)?;
    for _ in 0..3 {
        let text = vault.store().read(&p)?.unwrap_or_default();
        match invoices::mark_sent_with(
            vault,
            path,
            &revision(&text),
            now,
            today,
            Some(pdf.to_owned()),
            Some(detail(email, message_id)),
        )? {
            InvoiceSave::Saved { file } => return Ok(IssueResult::Issued { file }),
            InvoiceSave::ChangedOnDisk => continue,
        }
    }
    Err(fail(
        "The email went, but the invoice keeps changing on disk, so it isn't marked sent yet: use I sent it myself.",
    ))
}

/// RFC 6068: everything but unreserved characters percent-encoded.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.replace("\r\n", "\n").replace('\n', "\r\n").bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A `mailto:` link with the message's To, Cc, Bcc, subject and text.
pub fn mailto(message: &EmailMessage) -> String {
    let list = |l: &[String]| {
        l.iter()
            .map(|a| a.trim())
            .filter(|a| !a.is_empty())
            .map(|a| encode(a).replace("%40", "@"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut query = Vec::new();
    for (name, l) in [("cc", &message.cc), ("bcc", &message.bcc)] {
        if !list(l).is_empty() {
            query.push(format!("{name}={}", list(l)));
        }
    }
    query.push(format!("subject={}", encode(message.subject.trim())));
    query.push(format!("body={}", encode(&message.body)));
    format!("mailto:{}?{}", list(&message.to), query.join("&"))
}

/// "Prepare email", without an account: numbers the invoice, saves its PDF (noted in its
/// history) and gives a `mailto:` link. It isn't sent until the user says so.
#[allow(clippy::too_many_arguments)]
pub fn by_hand(
    vault: &Vault,
    vault_dir: &Path,
    path: &str,
    base: &str,
    first: Option<&FirstNumber>,
    expected: Option<&str>,
    message: &EmailMessage,
    now: &str,
    today: NaiveDate,
) -> Result<IssueResult> {
    let (path, _) = match invoices::numbered_for_send(vault, path, base, first, now, today)? {
        Ok(at) => at,
        Err(stop) => return Ok(stop),
    };
    let numbered = load(vault, &path)?;
    let number = numbered.number.clone().unwrap_or_default();
    if expected.map(str::trim) != Some(number.as_str()) {
        return not_sent(
            vault,
            &path,
            today,
            format!(
                "It got the number {number}, which the email didn't have yet. Check the email and prepare it again."
            ),
        );
    }
    let saved = match crate::pdf::invoice::save_on_send(vault, vault_dir, &numbered, today) {
        Ok(saved) => saved,
        Err(e) => {
            return not_sent(
                vault,
                &path,
                today,
                format!("It has its number, but its PDF couldn't be saved: {e}"),
            );
        }
    };
    invoices::note(vault, &path, now, "pdf_saved", Some(saved.clone()))?;
    Ok(IssueResult::Prepared {
        file: Box::new(invoices::load(vault, &path, today)?),
        pdf: saved,
        mailto: mailto(message),
    })
}
