//! A client's statement (#9): every sent invoice they still owe on, from one of the user's
//! companies, as a PDF. The app's template, or `templates/pdf/statement.typ` in the vault.

use chrono::NaiveDate;
use serde::Serialize;

use super::invoice::Prepared;
use crate::invoices::{self, InvoiceCard, compute};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// The app's own statement template.
pub const TEMPLATE: &str = include_str!("statement.typ");

/// A company a client owes to: one statement each.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct StatementFrom {
    pub identity: String,
    pub name: String,
}

/// The companies `client` still owes to, by name.
pub fn companies(vault: &Vault, client: &str, today: NaiveDate) -> Result<Vec<StatementFrom>> {
    let cards = invoices::list(vault, today)?;
    let mut from: Vec<StatementFrom> = Vec::new();
    for c in open(&cards, client, None) {
        let Some(identity) = c.identity.clone() else {
            continue;
        };
        if from.iter().any(|f| f.identity == identity) {
            continue;
        }
        let file = invoices::load(vault, &c.path, today)?;
        let name = file
            .invoice
            .snapshot
            .as_ref()
            .map(|s| s.from.name.clone())
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| identity.clone());
        from.push(StatementFrom { identity, name });
    }
    from.sort_by(|a, b| a.identity.cmp(&b.identity));
    Ok(from)
}

/// Sent invoices (not credit notes) of `client`, from `identity` if given, with something owed:
/// the earliest due first.
fn open<'a>(
    cards: &'a [InvoiceCard],
    client: &str,
    identity: Option<&str>,
) -> Vec<&'a InvoiceCard> {
    let mut open: Vec<&InvoiceCard> = cards
        .iter()
        .filter(|c| {
            c.problem.is_none()
                && c.owed > 0
                && c.kind.as_deref() != Some("credit_note")
                && c.client.as_deref() == Some(client)
                && identity.is_none_or(|i| c.identity.as_deref() == Some(i))
        })
        .collect();
    open.sort_by(|a, b| {
        (a.due_date.as_deref(), a.number.as_deref())
            .cmp(&(b.due_date.as_deref(), b.number.as_deref()))
    });
    open
}

#[derive(Serialize)]
struct Row {
    number: String,
    issue_date: String,
    due_date: String,
    total: String,
    owed: String,
    currency: String,
    /// "64 days", when past its due date.
    late: Option<String>,
}

#[derive(Serialize)]
struct Total {
    currency: String,
    owed: String,
    /// Of `owed`, what is past its due date; none when nothing is.
    late: Option<String>,
}

#[derive(Serialize)]
struct Data {
    version: u32,
    paper: String,
    /// For Typst's `lang`.
    language: String,
    labels: super::labels::StatementLabels,
    date: String,
    from: serde_json::Value,
    to: serde_json::Value,
    logo: serde_json::Value,
    payment: serde_json::Value,
    rows: Vec<Row>,
    totals: Vec<Total>,
}

/// What rendering the statement needs.
pub fn prepare(vault: &Vault, client: &str, identity: &str, today: NaiveDate) -> Result<Prepared> {
    let cards = invoices::list(vault, today)?;
    let open = open(&cards, client, Some(identity));
    let Some(latest) = open
        .iter()
        .max_by_key(|c| (c.issue_date.clone(), c.number.clone()))
    else {
        return Err(VaultError::Invalid {
            path: String::new(),
            message: "This client owes nothing on invoices from this company: there's no statement to make."
                .into(),
        });
    };
    // The company and the client as the latest open invoice printed them.
    let file = invoices::load(vault, &latest.path, today)?;
    let base = super::invoice::prepare(vault, &file.invoice, today)?;
    let loaded = invoices::Loaded::read(vault, &file.invoice)?;
    // The client's language and formats now: a statement is today's, not an invoice's.
    let style = crate::language::Style::of(
        &loaded.settings,
        loaded.client.as_ref().map(|(_, c)| c),
        None,
        "YYYY-MM-DD",
    );
    let words = super::labels::words(vault, &style.language)?.statement;
    let day = |iso: Option<&str>| style.iso(iso.unwrap_or_default());
    let money = |minor: i64, currency: &str| style.numbers.amount(minor, currency);

    let mut totals: Vec<(String, i64, i64)> = Vec::new();
    let rows = open
        .iter()
        .map(|c| {
            let currency = c.currency.clone().unwrap_or_default();
            let days = c
                .due_date
                .as_deref()
                .and_then(compute::date)
                .map(|d| (today - d).num_days())
                .filter(|d| *d > 0 && c.overdue);
            match totals.iter_mut().find(|t| t.0 == currency) {
                Some(t) => {
                    t.1 += c.owed;
                    t.2 += if days.is_some() { c.owed } else { 0 };
                }
                None => totals.push((
                    currency.clone(),
                    c.owed,
                    if days.is_some() { c.owed } else { 0 },
                )),
            }
            Row {
                number: c.number.clone().unwrap_or_default(),
                issue_date: day(c.issue_date.as_deref()),
                due_date: day(c.due_date.as_deref()),
                total: money(c.total, &currency),
                owed: money(c.owed, &currency),
                late: days.map(|d| words.late(d)),
                currency,
            }
        })
        .collect();
    let totals = totals
        .into_iter()
        .map(|(currency, owed, late)| Total {
            owed: money(owed, &currency),
            late: (late > 0).then(|| money(late, &currency)),
            currency,
        })
        .collect();

    let field = |k: &str| base.data.get(k).cloned().unwrap_or(serde_json::Value::Null);
    let data = Data {
        version: 1,
        paper: base
            .data
            .get("paper")
            .and_then(|p| p.as_str())
            .unwrap_or("a4")
            .to_owned(),
        language: super::labels::typst_lang(&style.language),
        labels: words.clone(),
        date: day(Some(&today.to_string())),
        from: field("from"),
        to: field("to"),
        logo: field("logo"),
        payment: field("payment"),
        rows,
        totals,
    };
    let path = VaultPath::new("templates/pdf/statement.typ")?;
    let template = vault
        .store()
        .read(&path)?
        .unwrap_or_else(|| TEMPLATE.to_owned());
    Ok(Prepared {
        name: "statement".into(),
        template,
        data: serde_json::to_value(data).map_err(|e| VaultError::Invalid {
            path: String::new(),
            message: e.to_string(),
        })?,
        files: base.files,
        today,
    })
}

/// The statement as a PDF file.
pub fn pdf(vault: &Vault, client: &str, identity: &str, today: NaiveDate) -> Result<Vec<u8>> {
    let p = prepare(vault, client, identity, today)?;
    super::render_pdf(&p.input()).map_err(|e| VaultError::Invalid {
        path: "templates/pdf/statement.typ".into(),
        message: format!("The statement template has a mistake: {e}"),
    })
}

/// "statement example-tech 2026-12-08.pdf".
pub fn file_name(client: &str, today: NaiveDate) -> String {
    format!("statement {client} {today}.pdf")
}

#[cfg(test)]
mod tests;
