//! Past invoices from a spreadsheet (a CSV): each row goes through the same steps as one made in
//! the app (draft, number, sent, paid), so numbers, snapshots and totals are what the app would
//! write. `check` runs it all on a copy of the vault first; `run` does it for real.
//!
//! Columns, by header (any case, any order, others ignored): Client, Invoice (the number; empty =
//! the next in its series), Price, Currency, Issue Date (DD/MM/YYYY or YYYY-MM-DD), Paid (empty =
//! not paid; a date = paid that day; anything else = paid, day unknown), and optionally
//! Description, Period from, Period to.

use std::path::Path;

use chrono::NaiveDate;
use serde::Serialize;

use super::{
    InvoiceSave, IssueResult, compute, issue, load, mark_sent, new_draft, note, payments, save,
};
use crate::model::{Invoice, Line, Period};
use crate::numbering::{FirstNumber, Need};
use crate::vault::{FileVault, Result, Vault, VaultError};

/// One row as read, and what came of it.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ImportRow {
    /// The row's line in the file (1 = the header).
    pub line: u32,
    pub client: String,
    /// The number in the file; empty = the next in its series.
    pub number: String,
    pub description: String,
    #[specta(type = f64)]
    pub amount: i64,
    pub currency: String,
    pub issue_date: String,
    pub paid: bool,
    /// The number it got, once imported (or would get, after a check).
    pub given: Option<String>,
    /// Why it isn't imported.
    pub problem: Option<String>,
}

#[derive(Debug, Clone, Default)]
struct Row {
    line: u32,
    /// Values past the header's last column: a comma in a value without quotes.
    extra: bool,
    client: String,
    number: String,
    price: String,
    currency: String,
    issue_date: String,
    paid: String,
    description: String,
    period_from: String,
    period_to: String,
}

/// Fields of a CSV text, with quotes; `;` when the header has more of them than commas.
pub(crate) fn records(text: &str) -> Vec<(u32, Vec<String>)> {
    let text = text.trim_start_matches('\u{feff}');
    let header = text.lines().next().unwrap_or_default();
    let sep = if header.matches(';').count() > header.matches(',').count() {
        ';'
    } else {
        ','
    };
    let mut out = Vec::new();
    let (mut field, mut fields) = (String::new(), Vec::new());
    let (mut quoted, mut line, mut start) = (false, 1u32, 1u32);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            c if c == sep && !quoted => fields.push(std::mem::take(&mut field)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                fields.push(std::mem::take(&mut field));
                out.push((start, std::mem::take(&mut fields)));
                line += 1;
                start = line;
            }
            c => {
                if c == '\n' {
                    line += 1;
                }
                field.push(c);
            }
        }
    }
    if !field.is_empty() || !fields.is_empty() {
        fields.push(field);
        out.push((start, fields));
    }
    out
}

fn rows(text: &str) -> std::result::Result<Vec<Row>, String> {
    let mut recs = records(text).into_iter();
    let Some((_, header)) = recs.next() else {
        return Err("The file is empty.".into());
    };
    let find = |names: &[&str]| {
        header.iter().position(|h| {
            let h = h.trim().to_lowercase();
            names.iter().any(|n| h == *n)
        })
    };
    let col = |names: &[&str], what: &str| {
        find(names).ok_or_else(|| format!("The file has no \"{what}\" column."))
    };
    let client = col(&["client", "customer"], "Client")?;
    let number = col(
        &["invoice", "number", "invoice no.", "invoice number"],
        "Invoice",
    )?;
    let price = col(&["price", "amount", "total"], "Price")?;
    let currency = col(&["currency"], "Currency")?;
    let date = col(&["issue date", "date", "issued"], "Issue Date")?;
    let paid = find(&["paid", "payed"]);
    let description = find(&["description"]);
    let from = find(&["period from", "from"]);
    let to = find(&["period to", "to"]);
    let get = |r: &Vec<String>, i: Option<usize>| {
        i.and_then(|i| r.get(i))
            .map(|s| s.trim().to_owned())
            .unwrap_or_default()
    };
    Ok(recs
        .filter(|(_, r)| !get(r, Some(client)).is_empty())
        .map(|(line, r)| Row {
            line,
            extra: r.iter().skip(header.len()).any(|v| !v.trim().is_empty()),
            client: get(&r, Some(client)),
            number: get(&r, Some(number)),
            price: get(&r, Some(price)),
            currency: get(&r, Some(currency)).to_uppercase(),
            issue_date: get(&r, Some(date)),
            paid: get(&r, paid),
            description: get(&r, description),
            period_from: get(&r, from),
            period_to: get(&r, to),
        })
        .collect())
}

/// "31/08/2026" or "2026-08-31".
fn day(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
        .or_else(|_| NaiveDate::parse_from_str(s.trim(), "%d/%m/%Y"))
        .ok()
}

/// "1,234.50" in minor units of `currency`.
fn minor(s: &str, currency: &str) -> Option<i64> {
    let t: String = s
        .chars()
        .filter(|c| !matches!(c, ',' | ' ' | '\u{a0}'))
        .collect();
    let digits = crate::money::minor_digits(currency) as usize;
    let (whole, frac) = t.split_once('.').unwrap_or((&t, ""));
    if whole.is_empty()
        || !whole.chars().all(|c| c.is_ascii_digit())
        || frac.len() > digits
        || !frac.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let frac = format!("{frac:0<digits$}");
    format!("{whole}{frac}").parse().ok()
}

/// The first run of digits after the prefix: `XT-12/2026` → 12.
fn seq_of(number: &str, prefix: &str) -> Option<u32> {
    let rest = number
        .get(..prefix.len())
        .filter(|p| p.eq_ignore_ascii_case(prefix))
        .map_or(number, |_| &number[prefix.len()..]);
    let digits: String = rest
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// Rows read and checked against the vault's clients, without changing anything.
fn read(vault: &Vault, text: &str) -> Result<Vec<(Row, ImportRow)>> {
    let rows = rows(text).map_err(|message| VaultError::Invalid {
        path: "import".into(),
        message,
    })?;
    let clients = crate::clients::list(vault)?;
    let cards = super::list(vault, NaiveDate::MIN)?;
    let existing: Vec<String> = cards.iter().filter_map(|c| c.number.clone()).collect();
    // A row without a number that matches an invoice already in the vault (its client, day,
    // amount and currency): most likely the same one, imported before.
    let twin = |client: &str, date: NaiveDate, amount: i64, currency: &str| {
        cards.iter().find(|c| {
            c.number.is_some()
                && c.kind.as_deref() != Some("credit_note")
                && c.client.as_deref() == Some(client)
                && c.issue_date.as_deref() == Some(compute::iso(date).as_str())
                && c.total == amount
                && c.currency.as_deref() == Some(currency)
        })
    };
    let mut out: Vec<(Row, ImportRow)> = rows
        .into_iter()
        .map(|r| {
            let found = clients
                .iter()
                .find(|c| c.name.trim().eq_ignore_ascii_case(&r.client) || c.slug == r.client);
            let date = day(&r.issue_date);
            let amount = minor(&r.price, &r.currency);
            let problem = if r.extra {
                Some("This row has more values than the file has columns: a value with a comma in it needs quotes, like \"Support, April\".".to_owned())
            } else if found.is_none() {
                Some(format!(
                    "No client called \"{}\": add them first.",
                    r.client
                ))
            } else if date.is_none() {
                Some(format!(
                    "\"{}\" isn't a date like 31/08/2026.",
                    r.issue_date
                ))
            } else if r.currency.len() != 3 {
                Some(format!("\"{}\" isn't a currency like EUR.", r.currency))
            } else if amount.is_none_or(|a| a <= 0) {
                Some(format!("\"{}\" isn't an amount like 300.00.", r.price))
            } else if existing.iter().any(|n| n.eq_ignore_ascii_case(&r.number)) {
                Some(format!("{} is in the vault already.", r.number))
            } else if let (true, Some(c), Some(d), Some(a)) =
                (r.number.is_empty(), found, date, amount)
                && let Some(t) = twin(&c.slug, d, a, &r.currency)
            {
                Some(format!(
                    "Looks like {}, in the vault already: same client, day and amount. Give it a number to import it anyway.",
                    t.number.as_deref().unwrap_or_default()
                ))
            } else {
                None
            };
            let shown = ImportRow {
                line: r.line,
                client: found.map_or_else(|| r.client.clone(), |c| c.name.clone()),
                number: r.number.clone(),
                description: if r.description.is_empty() {
                    "Services".into()
                } else {
                    r.description.clone()
                },
                amount: amount.unwrap_or(0),
                currency: r.currency.clone(),
                issue_date: date
                    .map(compute::iso)
                    .unwrap_or_else(|| r.issue_date.clone()),
                paid: !r.paid.is_empty(),
                given: None,
                problem,
            };
            let mut r = r;
            if let Some(c) = found {
                r.client = c.slug.clone();
            }
            (r, shown)
        })
        .collect();
    // Numbers follow issue dates: oldest first, and in a day, in number order.
    out.sort_by(|(a, x), (b, y)| {
        (&x.issue_date, seq_of(&a.number, ""), a.line).cmp(&(
            &y.issue_date,
            seq_of(&b.number, ""),
            b.line,
        ))
    });
    Ok(out)
}

/// One row through draft, number, sent and paid; the number it got.
/// `scratch`: the copy's folder, when checking; a wrong number is taken out of the copy again, so
/// the rows after it number as they will for real.
fn one(
    vault: &Vault,
    r: &Row,
    shown: &ImportRow,
    source: &str,
    now: &str,
    scratch: Option<&Path>,
) -> std::result::Result<String, String> {
    let on = day(&r.issue_date).ok_or("no date")?;
    let fail = |e: VaultError| e.to_string();
    let draft = new_draft(vault, Some(&r.client), now, on).map_err(fail)?;
    let period = match (day(&r.period_from), day(&r.period_to)) {
        (Some(a), Some(b)) => Some(Period {
            start: compute::iso(a),
            end: compute::iso(b),
            ..Default::default()
        }),
        _ => None,
    };
    let inv = Invoice {
        currency: Some(shown.currency.clone()),
        issue_date: Some(compute::iso(on)),
        period: period.clone(),
        lines: vec![Line {
            description: shown.description.clone(),
            amount: shown.amount,
            period,
            ..Default::default()
        }],
        ..draft.invoice.clone()
    };
    let drop_draft = |path: &str| {
        let _ = super::delete_draft(vault, path);
    };
    let saved = match save(vault, &draft.path, inv, &draft.revision, now, on).map_err(fail)? {
        InvoiceSave::Saved { file } => *file,
        InvoiceSave::ChangedOnDisk => return Err("The draft changed while importing.".into()),
    };
    let mut first: Option<FirstNumber> = None;
    let issued = loop {
        match issue(vault, &saved.path, &saved.revision, first.as_ref(), now, on).map_err(fail)? {
            IssueResult::Issued { file } => break *file,
            IssueResult::Needs {
                need: Need::First {
                    prefix, formats, ..
                },
            } if first.is_none() => {
                let Some(f) = formats.first() else {
                    drop_draft(&saved.path);
                    return Err("No number format for this series.".into());
                };
                first = Some(FirstNumber {
                    seq: seq_of(&r.number, &prefix).unwrap_or(1),
                    pattern: f.pattern.clone(),
                    seq_padding: f.seq_padding,
                });
            }
            other => {
                drop_draft(&saved.path);
                return Err(match other {
                    IssueResult::Needs {
                        need: Need::Earlier { number, date },
                    } => {
                        format!("{number} is dated {date}, later than this one.")
                    }
                    IssueResult::Needs {
                        need: Need::Taken { number },
                    } => {
                        format!("{number} is in the vault already.")
                    }
                    IssueResult::Needs {
                        need: Need::Prefix { client },
                    } => {
                        format!("{client} has no invoice prefix.")
                    }
                    IssueResult::Problem { message } => message,
                    o => format!("{o:?}"),
                });
            }
        }
    };
    let number = issued.invoice.number.clone().unwrap_or_default();
    if !r.number.is_empty() && !number.eq_ignore_ascii_case(&r.number) {
        if let Some(dir) = scratch {
            let _ = std::fs::remove_file(dir.join(&issued.path));
        }
        return Err(format!(
            "It would be numbered {number}, not {}: the series in the vault doesn't continue there.",
            r.number
        ));
    }
    note(
        vault,
        &issued.path,
        now,
        "imported",
        Some(source.to_owned()),
    )
    .map_err(fail)?;
    let file = load(vault, &issued.path, on).map_err(fail)?;
    let sent = match mark_sent(vault, &file.path, &file.revision, now, on, None).map_err(fail)? {
        InvoiceSave::Saved { file } => *file,
        InvoiceSave::ChangedOnDisk => return Err("It changed while importing.".into()),
    };
    if shown.paid {
        let when = day(&r.paid);
        let p = payments::NewPayment {
            date: compute::iso(when.unwrap_or(on)),
            amount: None,
            method: None,
            note: when
                .is_none()
                .then(|| "Imported as paid; the day isn't known.".to_owned()),
            ..Default::default()
        };
        payments::record(vault, &sent.path, &sent.revision, p, now, on).map_err(fail)?;
    }
    Ok(number)
}

fn go(
    vault: &Vault,
    text: &str,
    source: &str,
    now: &str,
    scratch: Option<&Path>,
    checked: Option<&[ImportRow]>,
) -> Result<Vec<ImportRow>> {
    let mut out = Vec::new();
    for (r, mut shown) in read(vault, text)? {
        // For real, only what the check passed: a refused row never gets a number.
        if let Some(problem) = checked
            .and_then(|c| c.iter().find(|c| c.line == r.line))
            .and_then(|c| c.problem.clone())
        {
            shown.problem.get_or_insert(problem);
        }
        if shown.problem.is_none() {
            match one(vault, &r, &shown, source, now, scratch) {
                Ok(n) => shown.given = Some(n),
                Err(e) => shown.problem = Some(e),
            }
        }
        out.push(shown);
    }
    out.sort_by_key(|r| r.line);
    Ok(out)
}

/// What importing would do: the whole import on a copy of the vault's records.
pub fn check(dir: &Path, text: &str, source: &str, now: &str) -> Result<Vec<ImportRow>> {
    let tmp = tempfile::tempdir().map_err(|e| VaultError::Io {
        path: "import".into(),
        message: e.to_string(),
    })?;
    for name in ["vault.toml", "services.toml", "tax.toml"] {
        let from = dir.join(name);
        if from.is_file() {
            std::fs::copy(&from, tmp.path().join(name)).map_err(|e| VaultError::Io {
                path: name.into(),
                message: e.to_string(),
            })?;
        }
    }
    for folder in ["clients", "identities", "blocks", "invoices", "drafts"] {
        copy_dir(&dir.join(folder), &tmp.path().join(folder))?;
    }
    let copy = Vault::new(FileVault::open(tmp.path())?);
    go(&copy, text, source, now, Some(tmp.path()), None)
}

/// Checks on a copy, then imports the rows that passed; every row with its number or problem.
pub fn run(
    vault: &Vault,
    dir: &Path,
    text: &str,
    source: &str,
    now: &str,
) -> Result<Vec<ImportRow>> {
    let checked = check(dir, text, source, now)?;
    go(vault, text, source, now, None, Some(&checked))
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    let io = |e: std::io::Error| VaultError::Io {
        path: from.display().to_string(),
        message: e.to_string(),
    };
    if !from.is_dir() {
        return Ok(());
    }
    std::fs::create_dir_all(to).map_err(io)?;
    for entry in std::fs::read_dir(from).map_err(io)? {
        let entry = entry.map_err(io)?;
        let target = to.join(entry.file_name());
        if entry.file_type().map_err(io)?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target).map_err(io)?;
        }
    }
    Ok(())
}
