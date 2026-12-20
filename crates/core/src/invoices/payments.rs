//! Payments on a sent invoice (F012): the status follows them, overdue is worked out from the due
//! date. A payment changes only `payments`, `status` and `history`: the invoice stays locked.

use chrono::NaiveDate;
use serde::Deserialize;

use super::{InvoiceSave, event, load, parse_path};
use crate::model::{Invoice, Payment};
use crate::pdf::data::money;
use crate::records::revision;
use crate::vault::{Result, Vault, VaultError, VaultPath};
use std::collections::BTreeMap;

/// A payment as typed in the app.
#[derive(Debug, Clone, Default, Deserialize, specta::Type)]
pub struct NewPayment {
    /// YYYY-MM-DD.
    pub date: String,
    /// Minor units; none = all that is owed.
    #[specta(type = Option<f64>)]
    pub amount: Option<i64>,
    pub method: Option<String>,
    pub note: Option<String>,
    /// What arrived, when it was paid in another currency (F043): minor units of
    /// `received_currency`.
    #[specta(type = Option<f64>)]
    #[serde(default)]
    pub received: Option<i64>,
    #[serde(default)]
    pub received_currency: Option<String>,
    /// The vault file it was paid by, such as a bank statement (#8).
    #[serde(default)]
    pub proof: Option<String>,
}

/// What arrived for a payment in another currency, as the app sends it.
#[derive(Debug, Clone, Deserialize, specta::Type)]
pub struct Received {
    /// Minor units of `currency`.
    #[specta(type = f64)]
    pub amount: i64,
    pub currency: String,
}

/// What arrived in another currency, checked: both or neither, more than zero, a currency other
/// than the invoice's own (in its own, the payment's amount says it already).
fn received_pair(
    path: &str,
    received: Option<i64>,
    currency: Option<String>,
    own: &str,
) -> Result<(Option<i64>, Option<String>)> {
    let currency = currency
        .map(|c| c.trim().to_uppercase())
        .filter(|c| !c.is_empty());
    match (received, currency) {
        (None, None) => Ok((None, None)),
        (Some(r), Some(c)) if r > 0 && c != own => Ok((Some(r), Some(c))),
        (Some(r), Some(_)) if r <= 0 => Err(refuse(path, "What arrived is more than zero.")),
        (Some(_), Some(c)) => Err(refuse(
            path,
            format!("The invoice is in {c} already: the payment's amount is what arrived."),
        )),
        _ => Err(refuse(
            path,
            "What arrived needs both an amount and its currency.",
        )),
    }
}

/// The invoice's total.
pub fn total(inv: &Invoice) -> i64 {
    inv.totals
        .as_ref()
        .map_or_else(|| inv.lines.iter().map(|l| l.amount).sum(), |t| t.total)
}

/// What has been paid.
pub fn paid(inv: &Invoice) -> i64 {
    inv.payments.iter().map(|p| p.amount).sum()
}

/// What is still owed, after payments and `credited` (its sent credit notes); nothing on a draft,
/// an invoice not sent, or a credit note.
pub fn owed(inv: &Invoice, credited: i64) -> i64 {
    if billed(inv) {
        (total(inv) - paid(inv) - credited).max(0)
    } else {
        0
    }
}

/// Sent and not fully paid, and its due date has passed.
pub fn overdue(inv: &Invoice, credited: i64, today: NaiveDate) -> bool {
    owed(inv, credited) > 0
        && inv
            .due_date
            .as_deref()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
            .is_some_and(|due| due < today)
}

/// Sent, part paid or paid: money is expected for it (never for a credit note or a quote).
fn billed(inv: &Invoice) -> bool {
    !inv.is_credit_note()
        && !inv.is_quote()
        && matches!(inv.state(), "sent" | "partially_paid" | "paid")
}

/// The status its payments and credit notes give it: paid once they cover the total.
fn status_from_payments(inv: &Invoice, credited: i64) -> &'static str {
    match paid(inv) {
        p if p + credited >= total(inv) => "paid",
        0 => "sent",
        _ => "partially_paid",
    }
}

/// Which invoice a credit note corrects, or what an invoice is known by: its company and number.
pub type Key = (String, String);

/// An invoice's key: its company (as issued) and number.
pub fn key(inv: &Invoice) -> Option<Key> {
    Some((inv.identity.clone()?, inv.number.clone()?))
}

/// The key of the invoice a sent credit note corrects; none for anything else.
fn corrects(inv: &Invoice) -> Option<Key> {
    let sent = matches!(inv.state(), "sent" | "partially_paid" | "paid");
    if !inv.is_credit_note() || !sent {
        return None;
    }
    Some((inv.identity.clone()?, inv.credits.clone()?))
}

/// The company's numbered invoices (credit notes are numbered there with its invoices).
fn company_files(vault: &Vault, identity: &str) -> Result<Vec<VaultPath>> {
    let dir = VaultPath::new(&format!("{}/{identity}", Invoice::ROOT))?;
    if !vault.store().exists(&dir) {
        return Ok(Vec::new());
    }
    crate::records::toml_files(vault, &dir)
}

/// What the sent credit notes correcting each invoice add up to, with their currency.
/// A file that can't be read is left out here; the list shows it as one that can't be read.
pub fn credits(vault: &Vault) -> Result<BTreeMap<Key, (Option<String>, i64)>> {
    let mut out = BTreeMap::new();
    for path in super::paths(vault)? {
        if let Ok(Some(inv)) = vault.load::<Invoice>(&path) {
            add(&mut out, &inv);
        }
    }
    Ok(out)
}

fn add(out: &mut BTreeMap<Key, (Option<String>, i64)>, note: &Invoice) {
    if let Some(k) = corrects(note) {
        let e = out.entry(k).or_insert((note.currency.clone(), 0));
        e.1 += total(note);
    }
}

/// What `credits` takes off `inv`: its credit notes in its own currency.
pub fn credited_from(credits: &BTreeMap<Key, (Option<String>, i64)>, inv: &Invoice) -> i64 {
    match key(inv).and_then(|k| credits.get(&k)) {
        Some((currency, sum)) if !inv.is_credit_note() && *currency == inv.currency => *sum,
        _ => 0,
    }
}

/// What sent credit notes take off `inv` (only its company's files are read).
pub fn credited(vault: &Vault, inv: &Invoice) -> Result<i64> {
    let Some(identity) = inv.identity.as_deref().filter(|_| !inv.is_credit_note()) else {
        return Ok(0);
    };
    let mut out = BTreeMap::new();
    for path in company_files(vault, identity)? {
        if let Ok(Some(note)) = vault.load::<Invoice>(&path)
            && note.is_credit_note()
        {
            add(&mut out, &note);
        }
    }
    Ok(credited_from(&out, inv))
}

/// The numbered invoice `key` names, and where it is.
pub fn find(vault: &Vault, key: &Key) -> Result<Option<(VaultPath, Invoice)>> {
    for path in company_files(vault, &key.0)? {
        if let Ok(Some(inv)) = vault.load::<Invoice>(&path)
            && !inv.is_credit_note()
            && inv.number.as_ref() == Some(&key.1)
        {
            return Ok(Some((path, inv)));
        }
    }
    Ok(None)
}

/// After a credit note was sent, cancelled or unlocked: the invoice it corrects takes the status
/// its payments and credit notes now give it, noting why in its history.
pub fn recheck(vault: &Vault, note: &Invoice, now: &str) -> Result<()> {
    let (Some(identity), Some(number)) = (note.identity.clone(), note.credits.clone()) else {
        return Ok(());
    };
    let Some((p, mut inv)) = find(vault, &(identity, number))? else {
        return Ok(());
    };
    if !billed(&inv) {
        return Ok(());
    }
    let status = status_from_payments(&inv, credited(vault, &inv)?);
    if inv.status == status {
        return Ok(());
    }
    inv.status = status.into();
    let what = match note.state() {
        "sent" | "partially_paid" | "paid" => "credited",
        _ => "credit_removed",
    };
    inv.history.push(event(now, what, note.number.clone()));
    vault.save(&p, &inv).map(|_| ())
}

fn refuse(path: &str, message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message: message.into(),
    }
}

/// Records a payment on a sent invoice; `base` is the revision it was read at.
pub fn record(
    vault: &Vault,
    path: &str,
    base: &str,
    new: NewPayment,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let p = parse_path(path)?;
    let Some((mut inv, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if revision(&text) != base {
        return Ok(InvoiceSave::ChangedOnDisk);
    }
    if inv.is_credit_note() {
        return Err(refuse(
            path,
            "A credit note isn't paid. It lowers what is outstanding on its invoice.",
        ));
    }
    if !billed(&inv) {
        return Err(refuse(
            path,
            if inv.is_draft() {
                "A draft can't be paid: send it first."
            } else {
                "This invoice isn't marked as sent yet: send it first."
            },
        ));
    }
    let date = NaiveDate::parse_from_str(new.date.trim(), "%Y-%m-%d")
        .map_err(|_| refuse(path, format!("\"{}\" isn't a date.", new.date)))?;
    let currency = inv.currency.clone().unwrap_or_default();
    let credited = credited(vault, &inv)?;
    let owed = owed(&inv, credited);
    if owed == 0 {
        return Err(refuse(path, "This invoice is paid already."));
    }
    let amount = new.amount.unwrap_or(owed);
    if amount <= 0 {
        return Err(refuse(path, "A payment is more than zero."));
    }
    if amount > owed {
        return Err(refuse(
            path,
            format!(
                "That's more than the outstanding amount, {} {currency}.",
                money(owed, &currency)
            ),
        ));
    }
    let (received, received_currency) =
        received_pair(path, new.received, new.received_currency, &currency)?;
    let text_or_none = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    inv.payments.push(Payment {
        date: date.format("%Y-%m-%d").to_string(),
        amount,
        method: text_or_none(new.method),
        note: text_or_none(new.note),
        received,
        received_currency,
        proof: text_or_none(new.proof),
        ..Default::default()
    });
    inv.status = status_from_payments(&inv, credited).into();
    inv.history.push(event(
        now,
        "paid",
        Some(format!(
            "{} {currency} on {}",
            money(amount, &currency),
            date.format("%Y-%m-%d")
        )),
    ));
    vault.save(&p, &inv)?;
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}

/// Sets or clears what arrived for payment number `index` (0 = the first): filled in later, from
/// the bank statement (F043). The payment itself doesn't change.
#[allow(clippy::too_many_arguments)]
pub fn set_received(
    vault: &Vault,
    path: &str,
    base: &str,
    index: usize,
    received: Option<i64>,
    received_currency: Option<String>,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let p = parse_path(path)?;
    let Some((mut inv, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if revision(&text) != base {
        return Ok(InvoiceSave::ChangedOnDisk);
    }
    let own = inv.currency.clone().unwrap_or_default();
    let (received, received_currency) = received_pair(path, received, received_currency, &own)?;
    let Some(payment) = inv.payments.get_mut(index) else {
        return Err(refuse(path, "There's no such payment."));
    };
    payment.received = received;
    payment.received_currency = received_currency.clone();
    let detail = match (received, &received_currency) {
        (Some(r), Some(c)) => format!(
            "{} {c} arrived for the payment on {}",
            money(r, c),
            payment.date
        ),
        _ => format!(
            "What arrived for the payment on {} was taken back",
            payment.date
        ),
    };
    inv.history.push(event(now, "received", Some(detail)));
    vault.save(&p, &inv)?;
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}

/// Takes back payment number `index` (0 = the first), keeping what it was in the history.
pub fn remove(
    vault: &Vault,
    path: &str,
    base: &str,
    index: usize,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let p = parse_path(path)?;
    let Some((mut inv, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if revision(&text) != base {
        return Ok(InvoiceSave::ChangedOnDisk);
    }
    if index >= inv.payments.len() {
        return Err(refuse(path, "That payment isn't on this invoice."));
    }
    let gone = inv.payments.remove(index);
    let currency = inv.currency.clone().unwrap_or_default();
    inv.status = status_from_payments(&inv, credited(vault, &inv)?).into();
    inv.history.push(event(
        now,
        "payment_removed",
        Some(format!(
            "{} {currency} on {}",
            money(gone.amount, &currency),
            gone.date
        )),
    ));
    vault.save(&p, &inv)?;
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}
