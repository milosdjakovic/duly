//! The VAT registration limits each company watches (F032, F043; decisions 0020, 0026, 0029). Each
//! limit counts, in its currency, the line amounts before tax whose code counts: on sent invoices
//! supplied in its window (`supplied`), or as paid in its window (`paid`: each payment's share of
//! the invoice whose codes count, what arrived when it was paid in another currency).
//! Behaviour: docs/product/behaviour/tax.md (TAX-13, TAX-15 … TAX-18).

use chrono::{Datelike, Months, NaiveDate};
use serde::Serialize;

use crate::invoices::{compute, payments};
use crate::model::{Identity, Invoice, TaxFile};
use crate::vault::{Result, Vault};

/// From this share of the limit on, it's "near".
pub const NEAR_BP: i128 = 8000;

/// One company's limit and where it stands.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct VatLimit {
    /// The company's slug and name.
    pub company: String,
    pub name: String,
    /// The limit's own name, when the company has more than one.
    pub label: Option<String>,
    /// `paid` or `supplied`.
    pub basis: String,
    #[specta(type = f64)]
    pub amount: i64,
    pub currency: String,
    /// The window, both days in it: YYYY-MM-DD.
    pub from: String,
    pub to: String,
    /// `rolling`, `calendar-year` or `previous-year`, and the months of a rolling one.
    pub window: String,
    pub months: Option<u32>,
    /// What counts, in `currency`.
    #[specta(type = f64)]
    pub counted: i64,
    /// Invoices in `currency` that add to it.
    pub invoices: u32,
    /// Lines in `currency` whose code doesn't count (services abroad, for one).
    #[specta(type = f64)]
    pub not_counted: i64,
    /// Invoices in any currency with a line whose code doesn't count.
    pub not_counted_invoices: u32,
    /// Counted as a share of the limit, in basis points (10000 = 100 %).
    pub share_bp: u32,
    /// `ok`, `near` (from 80 %) or `over` (at the limit or past it).
    pub level: String,
    /// Invoices in other currencies whose lines would count: not converted, so not added.
    pub other_currencies: Vec<OtherCurrency>,
    /// Paid limits: payments in another currency without what arrived, so not added.
    pub missing: Vec<Missing>,
}

/// A payment in another currency whose amount in the limit's currency isn't known.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Missing {
    /// The invoice's number and file.
    pub number: String,
    pub path: String,
    /// The payment's date and amount, in the invoice's currency.
    pub date: String,
    #[specta(type = f64)]
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct OtherCurrency {
    pub currency: String,
    #[specta(type = f64)]
    pub counted: i64,
    pub invoices: u32,
}

/// The first day of the window ending `today`.
fn window_start(window: &str, months: u32, today: NaiveDate) -> NaiveDate {
    if window == "calendar-year" {
        return NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today);
    }
    today
        .checked_sub_months(Months::new(months))
        .and_then(|d| d.succ_opt())
        .unwrap_or(today)
}

/// The window's first and last days, for a limit as of `today`.
fn window_range(window: &str, months: u32, today: NaiveDate) -> (NaiveDate, NaiveDate) {
    if window == "previous-year" {
        let y = today.year() - 1;
        let first = NaiveDate::from_ymd_opt(y, 1, 1).unwrap_or(today);
        let last = NaiveDate::from_ymd_opt(y, 12, 31).unwrap_or(today);
        return (first, last);
    }
    (window_start(window, months, today), today)
}

/// Every company that watches a limit (with an amount and a currency), as of `today`.
pub fn status(vault: &Vault, today: NaiveDate) -> Result<Vec<VatLimit>> {
    let tax = vault.load::<TaxFile>(&TaxFile::path())?.unwrap_or_default();
    let counts = |code: Option<&str>| {
        // A line with no code, or a code no longer in tax.toml, counts: better to warn early.
        code.and_then(|c| tax.code(c)).is_none_or(|c| c.counts())
    };
    let mut watched = Vec::new();
    for card in crate::identities::list(vault)? {
        let Ok(Some(company)) = vault.load::<Identity>(&Identity::path(&card.slug)?) else {
            continue;
        };
        for t in &company.tax_thresholds {
            let (Some(amount), Some(currency)) = (t.amount.filter(|a| *a > 0), t.currency.clone())
            else {
                continue;
            };
            let window = t.window.clone().unwrap_or_else(|| "rolling".into());
            let months = t.months.unwrap_or(12).clamp(1, 120);
            let (from, to) = window_range(&window, months, today);
            let basis = match t.basis.as_deref() {
                Some("paid") => "paid",
                _ => "supplied",
            };
            watched.push(Watched {
                company: card.slug.clone(),
                name: company.name.clone(),
                label: t.label.clone().filter(|l| !l.trim().is_empty()),
                amount,
                currency,
                window,
                months,
                basis,
                from,
                to,
            });
        }
    }
    if watched.is_empty() {
        return Ok(Vec::new());
    }

    let files: Vec<(String, Invoice)> = crate::invoices::paths(vault)?
        .iter()
        .filter_map(|p| Some((p.to_string(), vault.load::<Invoice>(p).ok().flatten()?)))
        .filter(|(_, i)| matches!(i.state(), "sent" | "partially_paid" | "paid"))
        .collect();
    let invoices: Vec<&Invoice> = files.iter().map(|(_, i)| i).collect();

    let mut out = Vec::new();
    for w in watched {
        let Watched {
            company: slug,
            name,
            label,
            amount,
            currency,
            window,
            months,
            basis,
            from,
            to,
        } = w;
        let mut l = VatLimit {
            company: slug.clone(),
            name,
            label,
            basis: basis.into(),
            amount,
            currency: currency.clone(),
            from: from.format("%Y-%m-%d").to_string(),
            to: to.format("%Y-%m-%d").to_string(),
            months: (window == "rolling").then_some(months),
            window,
            counted: 0,
            invoices: 0,
            not_counted: 0,
            not_counted_invoices: 0,
            share_bp: 0,
            level: "ok".into(),
            other_currencies: Vec::new(),
            missing: Vec::new(),
        };
        let ours = invoices
            .iter()
            .copied()
            .filter(|i| i.identity.as_deref() == Some(&slug));
        if basis == "paid" {
            for (path, inv) in files
                .iter()
                .filter(|(_, i)| i.identity.as_deref() == Some(&slug) && !i.is_credit_note())
            {
                count_paid(&mut l, path, inv, &counts, from, to);
            }
        } else {
            for inv in ours {
                // The date of supply, else the issue date: each read as a date first.
                let supplied = inv
                    .supply_date
                    .as_deref()
                    .and_then(compute::date)
                    .or_else(|| inv.issue_date.as_deref().and_then(compute::date));
                if !supplied.is_some_and(|d| d >= from && d <= to) {
                    continue;
                }
                let sign = if inv.is_credit_note() { -1 } else { 1 };
                let (mut yes, mut no) = (0i64, 0i64);
                for line in &inv.lines {
                    let amount = sign * line.amount;
                    if counts(line.tax.as_ref().map(|t| t.code.as_str())) {
                        yes = yes.saturating_add(amount);
                    } else {
                        no = no.saturating_add(amount);
                    }
                }
                if no != 0 && !inv.is_credit_note() {
                    l.not_counted_invoices += 1;
                }
                if inv.currency.as_deref() == Some(&currency) {
                    l.counted = l.counted.saturating_add(yes);
                    l.not_counted = l.not_counted.saturating_add(no);
                    if yes != 0 && !inv.is_credit_note() {
                        l.invoices += 1;
                    }
                } else if yes != 0 {
                    let c = inv.currency.clone().unwrap_or_default();
                    let invoices = u32::from(!inv.is_credit_note());
                    match l.other_currencies.iter_mut().find(|o| o.currency == c) {
                        Some(o) => {
                            o.counted = o.counted.saturating_add(yes);
                            o.invoices += invoices;
                        }
                        None => l.other_currencies.push(OtherCurrency {
                            currency: c,
                            counted: yes,
                            invoices,
                        }),
                    }
                }
            }
        }
        // Nothing left to count in a currency once its credit notes are taken off.
        l.other_currencies
            .retain(|o| o.counted > 0 && o.invoices > 0);
        let share = i128::from(l.counted.max(0)) * 10000 / i128::from(amount);
        l.share_bp = u32::try_from(share).unwrap_or(u32::MAX);
        l.level = if l.counted >= amount {
            "over"
        } else if share >= NEAR_BP {
            "near"
        } else {
            "ok"
        }
        .into();
        out.push(l);
    }
    Ok(out)
}

struct Watched {
    company: String,
    name: String,
    label: Option<String>,
    amount: i64,
    currency: String,
    window: String,
    months: u32,
    basis: &'static str,
    from: NaiveDate,
    to: NaiveDate,
}

/// Adds what `inv`'s payments in the window bring to a paid limit: each payment's share of the
/// invoice whose codes count, in the limit's currency (what arrived, when paid in another one).
fn count_paid(
    l: &mut VatLimit,
    path: &str,
    inv: &Invoice,
    counts: &impl Fn(Option<&str>) -> bool,
    from: NaiveDate,
    to: NaiveDate,
) {
    let total = i128::from(payments::total(inv));
    if total <= 0 {
        return;
    }
    let (mut yes, mut no) = (0i128, 0i128);
    for line in &inv.lines {
        if counts(line.tax.as_ref().map(|t| t.code.as_str())) {
            yes += i128::from(line.amount);
        } else {
            no += i128::from(line.amount);
        }
    }
    let share = |v: i64, part: i128| i64::try_from(i128::from(v) * part / total).unwrap_or(0);
    let mut added = false;
    for p in &inv.payments {
        if !compute::date(&p.date).is_some_and(|d| d >= from && d <= to) {
            continue;
        }
        let value = if inv.currency.as_deref() == Some(l.currency.as_str()) {
            Some(p.amount)
        } else if p.received_currency.as_deref() == Some(l.currency.as_str()) {
            p.received
        } else {
            None
        };
        match value {
            Some(v) => {
                l.counted = l.counted.saturating_add(share(v, yes));
                l.not_counted = l.not_counted.saturating_add(share(v, no));
                added |= yes != 0;
            }
            None if yes != 0 => l.missing.push(Missing {
                number: inv.number.clone().unwrap_or_default(),
                path: path.to_owned(),
                date: p.date.clone(),
                amount: p.amount,
                currency: inv.currency.clone().unwrap_or_default(),
            }),
            None => {}
        }
    }
    if added {
        l.invoices += 1;
    }
    if no != 0 && added {
        l.not_counted_invoices += 1;
    }
}

#[cfg(test)]
mod tests;
