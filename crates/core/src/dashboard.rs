//! The dashboard (F014): what to bill, what to send, who owes what, and the year in numbers.
//! Read-only; built from the invoice list and the schedules, today passed in.

use std::collections::BTreeMap;

use chrono::{Datelike, NaiveDate};
use serde::Serialize;

use crate::invoices::{self, InvoiceCard, compute};
use crate::model::Invoice;
use crate::schedules::{self, ScheduleCard};
use crate::vault::{Result, Vault};

/// What one client owes in one currency.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ClientOwed {
    pub client_name: String,
    pub currency: String,
    #[specta(type = f64)]
    pub owed: i64,
    /// Invoices not fully paid.
    pub count: u32,
    /// Of `owed`, what is past its due date.
    #[specta(type = f64)]
    pub overdue: i64,
}

/// How many days ahead "due soon" looks.
pub const SOON_DAYS: i64 = 14;

/// An invoice with money still owed: past its due date (`days` late), or due soon (`days` to go).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Late {
    pub card: InvoiceCard,
    #[specta(type = f64)]
    pub days: i64,
}

/// One currency's year.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct YearTotals {
    pub currency: String,
    /// Invoiced this year (sent invoices by issue date).
    #[specta(type = f64)]
    pub billed: i64,
    /// Paid this year (payments by date).
    #[specta(type = f64)]
    pub received: i64,
    /// Owed now, whenever invoiced.
    #[specta(type = f64)]
    pub open: i64,
    #[specta(type = f64)]
    pub overdue: i64,
    /// Billed and received per month of this year, January first.
    #[specta(type = Vec<f64>)]
    pub billed_by_month: Vec<i64>,
    #[specta(type = Vec<f64>)]
    pub received_by_month: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Dashboard {
    pub year: i32,
    /// Schedules with periods not billed yet.
    pub to_bill: Vec<ScheduleCard>,
    /// Drafts, ready to check and send.
    pub drafts: Vec<InvoiceCard>,
    /// Most days late first.
    pub late: Vec<Late>,
    /// Not late yet, due within `SOON_DAYS`: the nearest first.
    pub due_soon: Vec<Late>,
    /// Most owed first.
    pub unpaid: Vec<ClientOwed>,
    /// Currencies with the most billed first.
    pub totals: Vec<YearTotals>,
    /// The VAT registration limit of each company that watches one (F032).
    pub vat_limits: Vec<crate::threshold::VatLimit>,
    /// Files a sync service copied beside a record (F017).
    pub conflicts: Vec<crate::conflicts::Conflict>,
    /// Invoices of one company sharing a number (F017).
    pub duplicate_numbers: Vec<crate::conflicts::DuplicateNumber>,
}

fn counts(status: &str) -> bool {
    !matches!(status, "draft" | "issued" | "cancelled" | "")
}

pub fn build(vault: &Vault, today: NaiveDate) -> Result<Dashboard> {
    let year = today.year();
    let cards = invoices::list(vault, today)?;
    let to_bill = schedules::list(vault, today)?
        .into_iter()
        .filter(|s| !s.to_bill.is_empty() && s.problem.is_none())
        .collect();
    let drafts = cards
        .iter()
        .filter(|c| c.status == "draft" && c.problem.is_none())
        .cloned()
        .collect();

    let mut late: Vec<Late> = cards
        .iter()
        .filter(|c| c.overdue && c.owed > 0)
        .map(|c| Late {
            days: c
                .due_date
                .as_deref()
                .and_then(compute::date)
                .map_or(0, |d| (today - d).num_days()),
            card: c.clone(),
        })
        .collect();
    late.sort_by(|a, b| b.days.cmp(&a.days).then(a.card.path.cmp(&b.card.path)));

    let mut due_soon: Vec<Late> = cards
        .iter()
        .filter(|c| !c.overdue && c.owed > 0 && counts(&c.status) && c.problem.is_none())
        .filter_map(|c| {
            let due = c.due_date.as_deref().and_then(compute::date)?;
            let days = (due - today).num_days();
            (0..=SOON_DAYS).contains(&days).then(|| Late {
                days,
                card: c.clone(),
            })
        })
        .collect();
    due_soon.sort_by(|a, b| a.days.cmp(&b.days).then(a.card.path.cmp(&b.card.path)));

    let mut unpaid: BTreeMap<(String, String), ClientOwed> = BTreeMap::new();
    let mut totals: BTreeMap<String, YearTotals> = BTreeMap::new();
    let blank = |currency: &str| YearTotals {
        currency: currency.to_owned(),
        billed: 0,
        received: 0,
        open: 0,
        overdue: 0,
        billed_by_month: vec![0; 12],
        received_by_month: vec![0; 12],
    };
    for c in cards
        .iter()
        .filter(|c| counts(&c.status) && c.problem.is_none())
    {
        let currency = c.currency.clone().unwrap_or_default();
        let t = totals
            .entry(currency.clone())
            .or_insert_with(|| blank(&currency));
        t.open += c.owed;
        if c.overdue {
            t.overdue += c.owed;
        }
        if let Some(d) = c.issue_date.as_deref().and_then(compute::date)
            && d.year() == year
        {
            // A credit note takes off what its invoice billed.
            let billed = if c.kind.as_deref() == Some("credit_note") {
                -c.total
            } else {
                c.total
            };
            t.billed += billed;
            t.billed_by_month[d.month0() as usize] += billed;
        }
        if c.owed > 0 {
            let u = unpaid
                .entry((c.client_name.clone(), currency.clone()))
                .or_insert_with(|| ClientOwed {
                    client_name: c.client_name.clone(),
                    currency: currency.clone(),
                    owed: 0,
                    count: 0,
                    overdue: 0,
                });
            u.owed += c.owed;
            u.count += 1;
            if c.overdue {
                u.overdue += c.owed;
            }
        }
    }
    // Payments by the day they came in, whenever the invoice was made.
    for path in invoices::paths(vault)? {
        let Ok(Some(inv)) = vault.load::<Invoice>(&path) else {
            continue;
        };
        if !counts(&inv.status) {
            continue;
        }
        let currency = inv.currency.clone().unwrap_or_default();
        for p in &inv.payments {
            let Some(d) = compute::date(&p.date) else {
                continue;
            };
            if d.year() != year {
                continue;
            }
            let t = totals
                .entry(currency.clone())
                .or_insert_with(|| blank(&currency));
            t.received += p.amount;
            t.received_by_month[d.month0() as usize] += p.amount;
        }
    }

    let mut unpaid: Vec<ClientOwed> = unpaid.into_values().collect();
    unpaid.sort_by(|a, b| b.owed.cmp(&a.owed).then(a.client_name.cmp(&b.client_name)));
    let mut totals: Vec<YearTotals> = totals.into_values().collect();
    totals.sort_by(|a, b| b.billed.cmp(&a.billed).then(a.currency.cmp(&b.currency)));
    Ok(Dashboard {
        year,
        to_bill,
        drafts,
        late,
        due_soon,
        unpaid,
        totals,
        vat_limits: crate::threshold::status(vault, today)?,
        conflicts: crate::conflicts::find(vault)?,
        duplicate_numbers: crate::conflicts::duplicate_numbers(vault, today)?,
    })
}

#[cfg(test)]
mod tests;
