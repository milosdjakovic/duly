//! Correcting a sent invoice (F012): cancel it, or unlock it to fix it and send it again. Both
//! keep its number and file and record why in its history. Neither is allowed once something is
//! paid on it: the payment is taken back first, or a credit note corrects it.

use chrono::NaiveDate;

use super::{InvoiceFile, InvoiceSave, event, load, parse_path, payments};
use crate::model::Invoice;
use crate::records::revision;
use crate::vault::{Result, Vault, VaultError};

fn refuse(path: &str, message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message: message.into(),
    }
}

/// Reads the invoice at `path` as of `base`, if it's one these may change.
fn sent(
    vault: &Vault,
    path: &str,
    base: &str,
    what: &str,
) -> Result<Option<(crate::vault::VaultPath, Invoice)>> {
    let p = parse_path(path)?;
    let Some((inv, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if revision(&text) != base {
        return Ok(None);
    }
    match inv.state() {
        "draft" => Err(refuse(
            path,
            format!("A draft can't be {what}: change it, or delete it."),
        )),
        "cancelled" => Err(refuse(path, "This invoice is cancelled already.")),
        _ if !inv.payments.is_empty() => Err(refuse(
            path,
            format!(
                "Something is paid on it, so it can't be {what}. Take the payment back first, or correct it with a credit note."
            ),
        )),
        _ if payments::credited(vault, &inv)? > 0 => Err(refuse(
            path,
            format!(
                "A credit note corrects it, so it can't be {what}. Cancel the credit note first."
            ),
        )),
        _ => Ok(Some((p, inv))),
    }
}

fn why(reason: &str) -> Option<String> {
    Some(reason.trim().to_owned()).filter(|r| !r.is_empty())
}

/// Cancels a sent (or not sent) invoice with nothing paid: it keeps its number and file, and is
/// no longer owed. `reason` goes into its history.
pub fn cancel(
    vault: &Vault,
    path: &str,
    base: &str,
    reason: &str,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let Some((p, mut inv)) = sent(vault, path, base, "cancelled")? else {
        return Ok(InvoiceSave::ChangedOnDisk);
    };
    inv.status = "cancelled".into();
    inv.history.push(event(now, "cancelled", why(reason)));
    vault.save(&p, &inv)?;
    if inv.is_credit_note() {
        payments::recheck(vault, &inv, now)?;
    }
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}

/// Unlocks a sent invoice with nothing paid: it's "not sent" again, so its lines, dates and notes
/// can be fixed, and sending it marks it sent with the same number. `reason` is required: it's
/// kept in the history.
pub fn unlock(
    vault: &Vault,
    path: &str,
    base: &str,
    reason: &str,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let Some(reason) = why(reason) else {
        return Err(refuse(
            path,
            "Say why it's unlocked: it's kept with the invoice.",
        ));
    };
    let Some((p, mut inv)) = sent(vault, path, base, "unlocked")? else {
        return Ok(InvoiceSave::ChangedOnDisk);
    };
    if inv.state() == "issued" {
        return Err(refuse(
            path,
            "It isn't marked sent, so it can be changed already.",
        ));
    }
    inv.status = "issued".into();
    inv.history.push(event(now, "unlocked", Some(reason)));
    vault.save(&p, &inv)?;
    if inv.is_credit_note() {
        payments::recheck(vault, &inv, now)?;
    }
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}

/// A draft credit note correcting the sent invoice at `path`: the same client, company, currency
/// and period, and its lines to change. Numbered like the client's invoices when sent.
pub fn credit_note(vault: &Vault, path: &str, now: &str, today: NaiveDate) -> Result<InvoiceFile> {
    let p = parse_path(path)?;
    let Some(inv) = vault.load::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if inv.is_credit_note() {
        return Err(refuse(
            path,
            "This is a credit note itself: correct the invoice instead.",
        ));
    }
    if !matches!(inv.state(), "sent" | "partially_paid" | "paid") {
        return Err(refuse(
            path,
            "Only a sent invoice gets a credit note: a draft or one not sent can still be changed.",
        ));
    }
    let file = super::new_draft(vault, inv.client.as_deref(), now, today)?;
    let lines = inv
        .lines
        .iter()
        .map(|l| crate::model::Line {
            description: l.description.clone(),
            quantity: l.quantity,
            unit: l.unit.clone(),
            rate: l.rate,
            amount: l.amount,
            period: l.period.clone(),
            ..Default::default()
        })
        .collect();
    let note = Invoice {
        kind: Some("credit_note".into()),
        credits: inv.number.clone(),
        tax: inv.tax.clone(),
        identity: inv.identity.clone(),
        currency: inv.currency.clone(),
        period: inv.period.clone(),
        mode: inv.mode.clone(),
        lines,
        ..file.invoice.clone()
    };
    let changed = || {
        refuse(
            path,
            "The credit note changed on disk while it was made: try again.",
        )
    };
    // Written whole: what it is and corrects is set only here (saving it later keeps them).
    vault.save(&parse_path(&file.path)?, &note)?;
    let file = Box::new(load(vault, &file.path, today)?);
    // Lines take their tax automatically, as on the invoice; a line whose tax was chosen by hand
    // there (it differs from what it would get now) keeps it.
    let mut note = file.invoice.clone();
    let mut own = false;
    for (i, l) in note.lines.iter_mut().enumerate() {
        let was = inv
            .lines
            .get(i)
            .and_then(|l| l.tax.as_ref())
            .map(|t| t.code.clone());
        let now_auto = file
            .computed
            .lines
            .get(i)
            .and_then(|l| l.tax.as_ref())
            .map(|t| t.code.clone());
        if let Some(code) = was.filter(|c| !c.is_empty() && Some(c) != now_auto.as_ref()) {
            l.tax = Some(crate::model::LineTax {
                code,
                ..Default::default()
            });
            own = true;
        }
    }
    if !own {
        return Ok(*file);
    }
    match super::save(vault, &file.path, note, &file.revision, now, today)? {
        InvoiceSave::Saved { file } => Ok(*file),
        _ => Err(changed()),
    }
}

#[cfg(test)]
mod tests;
