//! Reminders for sent invoices not paid yet (F016): an email from `reminder-1` (the first) or
//! `reminder-2` (any after), with the invoice's PDF again, kept in its history as `reminded`.
//! Only the history changes; the invoice stays as it was sent.

use chrono::NaiveDate;

use super::fail;
use super::invoice::{self, EmailMessage, InvoiceEmail};
use super::outgoing::{Outgoing, Part};
use super::secrets::Secrets;
use super::send;
use crate::invoices::payments;
use crate::model::{EmailAccount, HistoryEntry, Invoice};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// Reminders sent so far.
pub fn sent_so_far(inv: &Invoice) -> usize {
    inv.history.iter().filter(|h| h.event == "reminded").count()
}

/// `reminder-1` for the first, `reminder-2` for any after.
pub fn template(inv: &Invoice) -> &'static str {
    if sent_so_far(inv) == 0 {
        "reminder-1"
    } else {
        "reminder-2"
    }
}

/// Why `inv` can't get a reminder, if it can't.
fn refused(vault: &Vault, inv: &Invoice) -> Result<Option<&'static str>> {
    if inv.is_credit_note() {
        return Ok(Some("A credit note gets no reminder."));
    }
    if !matches!(inv.status.as_str(), "sent" | "partially_paid") {
        return Ok(Some(if inv.status == "paid" {
            "This invoice is paid: no reminder needed."
        } else {
            "Only a sent invoice that isn't paid gets a reminder."
        }));
    }
    if payments::owed(inv, payments::credited(vault, inv)?) == 0 {
        return Ok(Some(
            "Nothing is outstanding on this invoice, so no reminder is needed.",
        ));
    }
    Ok(None)
}

/// The reminder for `inv`, filled in from its template.
pub fn compose(
    vault: &Vault,
    secrets: &dyn Secrets,
    inv: &Invoice,
    today: NaiveDate,
) -> Result<InvoiceEmail> {
    if let Some(why) = refused(vault, inv)? {
        return Err(fail(why));
    }
    invoice::compose_with(vault, secrets, inv, today, Some(template(inv)))
}

/// The reminder, ready to go.
pub struct Ready {
    pub account: EmailAccount,
    pub email: Outgoing,
}

/// Checks the invoice, account and addresses, and builds the email with the invoice's PDF.
pub fn prepare(
    vault: &Vault,
    secrets: &dyn Secrets,
    path: &str,
    message: &EmailMessage,
    today: NaiveDate,
) -> Result<Ready> {
    let inv = load(vault, path)?;
    if let Some(why) = refused(vault, &inv)? {
        return Err(fail(why));
    }
    let account = send::checked(vault, secrets, &inv, message)?;
    let pdf = Part {
        name: crate::pdf::invoice::file_name(&inv, None),
        content_type: "application/pdf".into(),
        bytes: crate::pdf::invoice::pdf(vault, &inv, today)?,
    };
    let email = invoice::outgoing(vault, &inv, &account, message, vec![pdf])?;
    Ok(Ready { account, email })
}

/// After the server took it: `reminded` in the history, with the reminder's number and email.
pub fn record(
    vault: &Vault,
    path: &str,
    email: &Outgoing,
    message_id: &str,
    now: &str,
) -> Result<()> {
    add(vault, path, &send::detail(email, message_id), now)
}

/// A reminder I sent myself (`how`: "Sent by hand", "Prepared in the mail app"), in the history.
pub fn record_by_hand(vault: &Vault, path: &str, how: &str, now: &str) -> Result<()> {
    let inv = load(vault, path)?;
    if let Some(why) = refused(vault, &inv)? {
        return Err(fail(why));
    }
    add(vault, path, how, now)
}

fn add(vault: &Vault, path: &str, detail: &str, now: &str) -> Result<()> {
    let p = VaultPath::new(path)?;
    let mut inv = load(vault, path)?;
    let n = sent_so_far(&inv) + 1;
    inv.history.push(HistoryEntry {
        at: now.to_owned(),
        event: "reminded".into(),
        detail: Some(format!("Reminder {n}. {detail}")),
        ..Default::default()
    });
    vault.save(&p, &inv)?;
    Ok(())
}

fn load(vault: &Vault, path: &str) -> Result<Invoice> {
    vault
        .load::<Invoice>(&VaultPath::new(path)?)?
        .ok_or_else(|| VaultError::NotFound {
            path: path.to_owned(),
        })
}

/// A reminder that went: the invoice with it in its history, and why its copy in Sent didn't
/// save, if it didn't (MAIL-18).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct ReminderSent {
    pub file: crate::invoices::InvoiceFile,
    pub copy_problem: Option<String>,
}
