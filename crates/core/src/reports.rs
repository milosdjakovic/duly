//! Reports (F018): income, unpaid invoices by age, and tax for a period, per company and client.
//! Read only. The same rules as the dashboard, so their numbers agree: sent, part paid and paid
//! invoices count; billed by issue date (a credit note takes off on its own); received by each
//! payment's date; a total per currency, never converted. Tax by date of supply, per tax category
//! and rate as printed on the invoices, with the codes that gave them.
//! Behaviour: docs/product/behaviour/reports.md (REPORT-01 to REPORT-08).

use std::collections::BTreeMap;

use chrono::{Datelike, Months, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::invoices::{self, InvoiceCard, compute};
use crate::model::{Invoice, TaxFile};
use crate::vault::{Result, Vault, VaultError};

/// What a report counts: a period (both days included), and one company or client, or all.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ReportFilter {
    /// `YYYY-MM-DD`.
    pub from: String,
    pub to: String,
    pub company: Option<String>,
    pub client: Option<String>,
}

/// A period the filter offers by name.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct NamedPeriod {
    pub id: String,
    pub label: String,
    pub from: String,
    pub to: String,
}

/// One row of Income: a month or a client, in one currency.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct IncomeRow {
    /// "Mar 2026", or the client's name.
    pub label: String,
    pub currency: String,
    #[specta(type = f64)]
    pub billed: i64,
    #[specta(type = f64)]
    pub received: i64,
    /// Invoices billed (credit notes not counted).
    pub invoices: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Income {
    /// Every month of the period, for each currency with anything in it.
    pub by_month: Vec<IncomeRow>,
    pub by_client: Vec<IncomeRow>,
    /// One per currency; `label` is "Total".
    pub totals: Vec<IncomeRow>,
}

/// The groups Unpaid sorts by: days after the due date.
pub const AGE_GROUPS: [&str; 5] = [
    "Not due yet",
    "1 to 30 days",
    "31 to 60 days",
    "61 to 90 days",
    "More than 90 days",
];

/// What one client owes in one currency, by how late.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct UnpaidRow {
    pub client_name: String,
    /// The client's slug, to open their invoices; none for the totals.
    pub client: Option<String>,
    pub currency: String,
    /// In the order of [`AGE_GROUPS`].
    #[specta(type = Vec<f64>)]
    pub groups: Vec<i64>,
    #[specta(type = f64)]
    pub owed: i64,
    pub invoices: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Unpaid {
    pub as_of: String,
    pub groups: Vec<String>,
    pub rows: Vec<UnpaidRow>,
    /// One per currency; `client_name` is "Total".
    pub totals: Vec<UnpaidRow>,
}

/// Tax of one company in one currency at one category and rate.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct TaxRow {
    pub company: String,
    pub company_name: String,
    pub currency: String,
    /// EN 16931 category (S, Z, E, AE, O and so on).
    pub category: String,
    pub rate_bp: u32,
    /// The labels of the tax codes that gave it.
    pub codes: Vec<String>,
    pub invoices: u32,
    #[specta(type = f64)]
    pub base: i64,
    #[specta(type = f64)]
    pub tax: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct TaxReport {
    pub rows: Vec<TaxRow>,
}

fn bad(message: String) -> VaultError {
    VaultError::Invalid {
        path: String::new(),
        message,
    }
}

fn day(text: &str) -> Result<NaiveDate> {
    compute::date(text).ok_or_else(|| bad(format!("\"{text}\" isn't a date.")))
}

struct Range {
    from: NaiveDate,
    to: NaiveDate,
}

impl ReportFilter {
    fn range(&self) -> Result<Range> {
        let (from, to) = (day(&self.from)?, day(&self.to)?);
        if from > to {
            return Err(bad("The period ends before it starts.".into()));
        }
        Ok(Range { from, to })
    }

    fn takes(&self, company: Option<&str>, client: Option<&str>) -> bool {
        let same = |want: &Option<String>, have: Option<&str>| {
            want.as_deref()
                .is_none_or(|w| w.is_empty() || have == Some(w))
        };
        same(&self.company, company) && same(&self.client, client)
    }
}

impl Range {
    fn has(&self, d: NaiveDate) -> bool {
        d >= self.from && d <= self.to
    }
}

fn counts(status: &str) -> bool {
    !matches!(status, "draft" | "issued" | "cancelled" | "")
}

fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

fn first_of_month(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

fn last_of_month(d: NaiveDate) -> NaiveDate {
    first_of_month(d)
        .checked_add_months(Months::new(1))
        .and_then(|n| n.pred_opt())
        .unwrap_or(d)
}

fn quarter_start(d: NaiveDate) -> NaiveDate {
    NaiveDate::from_ymd_opt(d.year(), (d.month0() / 3) * 3 + 1, 1).unwrap_or(d)
}

/// The periods the filter offers, worked out from today.
pub fn periods(today: NaiveDate) -> Vec<NamedPeriod> {
    let month = first_of_month(today);
    let last_month = month.checked_sub_months(Months::new(1)).unwrap_or(month);
    let quarter = quarter_start(today);
    let last_quarter = quarter
        .checked_sub_months(Months::new(3))
        .unwrap_or(quarter);
    let year = NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(today);
    let last_year = NaiveDate::from_ymd_opt(today.year() - 1, 1, 1).unwrap_or(year);
    let p = |id: &str, label: &str, from: NaiveDate, to: NaiveDate| NamedPeriod {
        id: id.into(),
        label: label.into(),
        from: iso(from),
        to: iso(to),
    };
    vec![
        p("this-month", "This month", month, last_of_month(month)),
        p(
            "last-month",
            "Last month",
            last_month,
            last_of_month(last_month),
        ),
        p(
            "this-quarter",
            "This quarter",
            quarter,
            last_of_month(
                quarter
                    .checked_add_months(Months::new(2))
                    .unwrap_or(quarter),
            ),
        ),
        p(
            "last-quarter",
            "Last quarter",
            last_quarter,
            last_of_month(
                last_quarter
                    .checked_add_months(Months::new(2))
                    .unwrap_or(last_quarter),
            ),
        ),
        p(
            "this-year",
            "This year",
            year,
            NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap_or(today),
        ),
        p(
            "last-year",
            "Last year",
            last_year,
            NaiveDate::from_ymd_opt(today.year() - 1, 12, 31).unwrap_or(last_year),
        ),
    ]
}

fn row(label: &str, currency: &str) -> IncomeRow {
    IncomeRow {
        label: label.into(),
        currency: currency.into(),
        billed: 0,
        received: 0,
        invoices: 0,
    }
}

/// Billed and received in the period, by month, by client, and in all.
pub fn income(vault: &Vault, filter: &ReportFilter, today: NaiveDate) -> Result<Income> {
    let range = filter.range()?;
    let cards = invoices::list(vault, today)?;
    // (month, currency) and (client, currency): two clients of the same name stay apart.
    let mut months: BTreeMap<(NaiveDate, String), IncomeRow> = BTreeMap::new();
    let mut clients: BTreeMap<(String, String), IncomeRow> = BTreeMap::new();
    let mut totals: BTreeMap<String, IncomeRow> = BTreeMap::new();
    let mut add = |on: NaiveDate,
                   (key, client): (&str, &str),
                   currency: &str,
                   billed: i64,
                   received: i64,
                   invoice: bool| {
        let month = first_of_month(on);
        for r in [
            months
                .entry((month, currency.into()))
                .or_insert_with(|| row(&month.format("%b %Y").to_string(), currency)),
            clients
                .entry((key.into(), currency.into()))
                .or_insert_with(|| row(client, currency)),
            totals
                .entry(currency.into())
                .or_insert_with(|| row("Total", currency)),
        ] {
            r.billed += billed;
            r.received += received;
            r.invoices += u32::from(invoice);
        }
    };
    for c in cards
        .iter()
        .filter(|c| counts(&c.status) && c.problem.is_none())
    {
        if !filter.takes(c.identity.as_deref(), c.client.as_deref()) {
            continue;
        }
        let Some(d) = c.issue_date.as_deref().and_then(compute::date) else {
            continue;
        };
        if !range.has(d) {
            continue;
        }
        let credit = c.kind.as_deref() == Some("credit_note");
        let billed = if credit { -c.total } else { c.total };
        add(
            d,
            (
                c.client.as_deref().unwrap_or(&c.client_name),
                &c.client_name,
            ),
            c.currency.as_deref().unwrap_or_default(),
            billed,
            0,
            !credit,
        );
    }
    // Payments by the day they came in, whenever the invoice was made (as the dashboard).
    let names: BTreeMap<&str, &InvoiceCard> = cards.iter().map(|c| (c.path.as_str(), c)).collect();
    for path in invoices::paths(vault)? {
        let Ok(Some(inv)) = vault.load::<Invoice>(&path) else {
            continue;
        };
        if !counts(&inv.status) || !filter.takes(inv.identity.as_deref(), inv.client.as_deref()) {
            continue;
        }
        let path = path.to_string();
        let client = names
            .get(path.as_str())
            .map(|c| c.client_name.clone())
            .or_else(|| inv.client.clone())
            .unwrap_or_default();
        let key = inv.client.clone().unwrap_or_else(|| client.clone());
        let currency = inv.currency.clone().unwrap_or_default();
        for p in &inv.payments {
            if let Some(d) = compute::date(&p.date).filter(|d| range.has(*d)) {
                add(d, (&key, &client), &currency, 0, p.amount, false);
            }
        }
    }

    // Every month of the period, for each currency that has anything.
    let mut by_month = Vec::new();
    for currency in totals.keys() {
        let mut m = first_of_month(range.from);
        while m <= range.to {
            by_month.push(
                months
                    .remove(&(m, currency.clone()))
                    .unwrap_or_else(|| row(&m.format("%b %Y").to_string(), currency)),
            );
            let Some(next) = m.checked_add_months(Months::new(1)) else {
                break;
            };
            m = next;
        }
    }
    let mut by_client: Vec<IncomeRow> = clients.into_values().collect();
    by_client.sort_by(|a, b| {
        a.currency
            .cmp(&b.currency)
            .then(b.billed.cmp(&a.billed))
            .then(a.label.cmp(&b.label))
    });
    Ok(Income {
        by_month,
        by_client,
        totals: totals.into_values().collect(),
    })
}

/// The group of an invoice `days` after its due date (0 or less: not due yet).
pub fn age_group(days: i64) -> usize {
    match days {
        ..=0 => 0,
        1..=30 => 1,
        31..=60 => 2,
        61..=90 => 3,
        _ => 4,
    }
}

fn unpaid_row(name: &str, client: Option<String>, currency: &str) -> UnpaidRow {
    UnpaidRow {
        client_name: name.into(),
        client,
        currency: currency.into(),
        groups: vec![0; AGE_GROUPS.len()],
        owed: 0,
        invoices: 0,
    }
}

/// What is owed today, per client, by how late. The filter's company and client apply; its
/// period doesn't: what is owed is owed whenever it was billed.
pub fn unpaid(vault: &Vault, filter: &ReportFilter, today: NaiveDate) -> Result<Unpaid> {
    let mut rows: BTreeMap<(String, String), UnpaidRow> = BTreeMap::new();
    let mut totals: BTreeMap<String, UnpaidRow> = BTreeMap::new();
    for c in invoices::list(vault, today)?
        .iter()
        .filter(|c| counts(&c.status) && c.problem.is_none() && c.owed > 0)
    {
        if !filter.takes(c.identity.as_deref(), c.client.as_deref()) {
            continue;
        }
        let currency = c.currency.clone().unwrap_or_default();
        let days = c
            .due_date
            .as_deref()
            .and_then(compute::date)
            .map_or(0, |d| (today - d).num_days());
        let g = age_group(days);
        for r in [
            rows.entry((
                c.client.clone().unwrap_or_else(|| c.client_name.clone()),
                currency.clone(),
            ))
            .or_insert_with(|| unpaid_row(&c.client_name, c.client.clone(), &currency)),
            totals
                .entry(currency.clone())
                .or_insert_with(|| unpaid_row("Total", None, &currency)),
        ] {
            r.groups[g] += c.owed;
            r.owed += c.owed;
            r.invoices += 1;
        }
    }
    let mut rows: Vec<UnpaidRow> = rows.into_values().collect();
    rows.sort_by(|a, b| {
        a.currency
            .cmp(&b.currency)
            .then(b.owed.cmp(&a.owed))
            .then(a.client_name.cmp(&b.client_name))
    });
    Ok(Unpaid {
        as_of: iso(today),
        groups: AGE_GROUPS.iter().map(|g| (*g).to_owned()).collect(),
        rows,
        totals: totals.into_values().collect(),
    })
}

/// Tax on the invoices supplied in the period, per company, currency, category and rate.
pub fn tax(vault: &Vault, filter: &ReportFilter, today: NaiveDate) -> Result<TaxReport> {
    let range = filter.range()?;
    let codes = vault.load::<TaxFile>(&TaxFile::path())?.unwrap_or_default();
    let label = |id: &str| {
        codes
            .code(id)
            .map_or_else(|| id.to_owned(), |c| c.label.clone())
    };
    let mut rows: BTreeMap<(String, String, String, u32), TaxRow> = BTreeMap::new();
    for c in invoices::list(vault, today)?
        .iter()
        .filter(|c| counts(&c.status) && c.problem.is_none())
    {
        if !filter.takes(c.identity.as_deref(), c.client.as_deref()) {
            continue;
        }
        let file = invoices::load(vault, &c.path, today)?;
        let k = &file.computed;
        if !compute::date(&k.supply_date).is_some_and(|d| range.has(d)) {
            continue;
        }
        let sign = if file.invoice.is_credit_note() { -1 } else { 1 };
        let company = k.identity.clone().unwrap_or_default();
        let currency = k.currency.clone().unwrap_or_default();
        // Lines with no tax code aren't in the invoice's tax summary; they count all the same,
        // as supplies with no tax (category "" on the row, "No tax code" on screen).
        let untaxed: i64 = k
            .lines
            .iter()
            .filter(|l| l.tax.is_none())
            .map(|l| l.amount)
            .sum();
        let none = (untaxed != 0).then(|| crate::model::TaxSummary {
            base: untaxed,
            ..Default::default()
        });
        for s in k.tax_summary.iter().chain(none.as_ref()) {
            let r = rows
                .entry((
                    company.clone(),
                    currency.clone(),
                    s.category.clone(),
                    s.rate_bp,
                ))
                .or_insert_with(|| TaxRow {
                    company: company.clone(),
                    company_name: k.from.name.clone(),
                    currency: currency.clone(),
                    category: s.category.clone(),
                    rate_bp: s.rate_bp,
                    codes: Vec::new(),
                    invoices: 0,
                    base: 0,
                    tax: 0,
                });
            r.base += sign * s.base;
            r.tax += sign * s.tax;
            r.invoices += u32::from(sign > 0);
            if s.category.is_empty() {
                continue;
            }
            let used = k.lines.iter().filter_map(|l| l.tax.as_ref()).filter(|t| {
                t.category.as_deref().unwrap_or_default() == s.category
                    && t.rate_bp.unwrap_or(0) == s.rate_bp
            });
            for t in used {
                let l = label(&t.code);
                if !r.codes.contains(&l) {
                    r.codes.push(l);
                }
            }
        }
    }
    Ok(TaxReport {
        rows: rows.into_values().collect(),
    })
}

/// Which report, for CSV.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum ReportKind {
    Income,
    Unpaid,
    Tax,
}

/// A report as CSV, with the rows and amounts the screen shows.
pub fn csv(
    vault: &Vault,
    kind: ReportKind,
    filter: &ReportFilter,
    today: NaiveDate,
) -> Result<String> {
    use crate::export::{field, plain};
    let line = |cells: Vec<String>| cells.iter().map(|c| field(c)).collect::<Vec<_>>().join(",");
    let mut out = Vec::new();
    match kind {
        ReportKind::Income => {
            let r = income(vault, filter, today)?;
            out.push("section,label,currency,billed,received,invoices".to_owned());
            for (section, rows) in [
                ("month", &r.by_month),
                ("client", &r.by_client),
                ("total", &r.totals),
            ] {
                for x in rows {
                    out.push(line(vec![
                        section.into(),
                        x.label.clone(),
                        x.currency.clone(),
                        plain(x.billed, &x.currency),
                        plain(x.received, &x.currency),
                        x.invoices.to_string(),
                    ]));
                }
            }
        }
        ReportKind::Unpaid => {
            let r = unpaid(vault, filter, today)?;
            out.push(format!(
                "client,currency,{},owed,invoices",
                AGE_GROUPS
                    .iter()
                    .map(|g| field(g))
                    .collect::<Vec<_>>()
                    .join(",")
            ));
            for x in r.rows.iter().chain(&r.totals) {
                let mut cells = vec![x.client_name.clone(), x.currency.clone()];
                cells.extend(x.groups.iter().map(|g| plain(*g, &x.currency)));
                cells.push(plain(x.owed, &x.currency));
                cells.push(x.invoices.to_string());
                out.push(line(cells));
            }
        }
        ReportKind::Tax => {
            let r = tax(vault, filter, today)?;
            out.push("company,currency,category,rate,codes,invoices,base,tax".to_owned());
            for x in &r.rows {
                out.push(line(vec![
                    x.company_name.clone(),
                    x.currency.clone(),
                    x.category.clone(),
                    format!("{}.{:02}", x.rate_bp / 100, x.rate_bp % 100),
                    if x.category.is_empty() {
                        "No tax code".to_owned()
                    } else {
                        x.codes.join("; ")
                    },
                    x.invoices.to_string(),
                    plain(x.base, &x.currency),
                    plain(x.tax, &x.currency),
                ]));
            }
        }
    }
    Ok(out.join("\n") + "\n")
}

#[cfg(test)]
mod tests;
