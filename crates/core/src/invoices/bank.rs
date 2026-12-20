//! Payments from a bank statement (#8): the CSV a bank exports is read, each incoming payment is
//! matched to the invoice it pays, and once checked they are recorded as by hand, with the
//! statement copied into the vault as their proof (docs/product/behaviour/payments.md, PAY-17 to
//! PAY-22).
//!
//! - Columns are found by their names, in English and Serbian, or chosen by hand.
//! - A row pays the invoice whose number is in its text; else the one invoice owing its amount in
//!   its currency, the payer's name breaking a tie. Money in another currency pays an invoice in
//!   full and keeps what arrived.
//! - A row already recorded (an invoice paid that day with that amount) is never recorded again.

use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use super::import::records;
use super::payments::{self, NewPayment};
use super::{InvoiceSave, paths};
use crate::model::{Invoice, Payment};
use crate::pdf::data::money;
use crate::records::revision;
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// Where the statements a payment was recorded from are kept: `payments/<year>/<file name>`.
pub const ROOT: &str = "payments";

/// Which column holds what, counted from 0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Columns {
    /// The record the column names are on (0 = the file's first); lines above it are a heading.
    pub header: u32,
    pub date: Option<u32>,
    /// An amount, money out written below zero.
    pub amount: Option<u32>,
    /// Money in only; a row with none here is money out. Used before `amount`.
    pub credit: Option<u32>,
    /// What the payer wrote: description, purpose, reference. Searched for invoice numbers.
    pub text: Vec<u32>,
    pub payer: Option<u32>,
    pub currency: Option<u32>,
    /// The order of a date's parts: `dmy`, `mdy` (a year first is always read as such).
    pub date_order: String,
    /// The account's currency, for a file without a currency column.
    pub account_currency: String,
}

/// A statement as read, its rows matched.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Statement {
    pub name: String,
    /// The column names, for choosing them by hand.
    pub headers: Vec<String>,
    pub columns: Columns,
    /// Money in, in the file's order.
    pub rows: Vec<BankRow>,
    /// The invoices owed, any of which a row can be set to pay.
    pub open: Vec<OpenInvoice>,
    /// Why no rows can be read: the date or amount column isn't known.
    pub problem: Option<String>,
}

/// One payment in, and the invoice it pays.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct BankRow {
    /// Its line in the file.
    pub line: u32,
    /// YYYY-MM-DD; as written when it can't be read.
    pub date: String,
    /// Minor units of `currency`.
    #[specta(type = f64)]
    pub amount: i64,
    pub currency: String,
    pub payer: String,
    pub text: String,
    /// The invoice's path.
    pub invoice: Option<String>,
    pub number: Option<String>,
    /// `number`, `amount`, or `chosen` by hand.
    pub how: Option<String>,
    /// What is recorded on the invoice, in its currency.
    #[specta(type = f64)]
    pub pays: i64,
    /// The invoice's currency, which `pays` is in.
    pub pays_currency: Option<String>,
    /// What arrived, when the invoice is in another currency.
    #[specta(type = Option<f64>)]
    pub received: Option<i64>,
    pub received_currency: Option<String>,
    /// Said of the match: more arrived than was owed.
    pub note: Option<String>,
    /// Recorded on this invoice already (its number): not recorded again.
    pub already: Option<String>,
    /// Why it can't be recorded as it is.
    pub problem: Option<String>,
}

/// An invoice that is owed.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct OpenInvoice {
    pub path: String,
    pub number: String,
    pub client: String,
    #[specta(type = f64)]
    pub owed: i64,
    pub currency: String,
}

/// What recording did.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Recorded {
    pub recorded: u32,
    /// The statement's copy in the vault; empty when nothing was recorded.
    pub proof: String,
    /// Rows that couldn't be recorded, with why.
    pub failed: Vec<RowFailure>,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct RowFailure {
    pub line: u32,
    pub message: String,
}

/// An invoice money could be for: sent, not a credit note or a quote.
struct Candidate {
    path: String,
    number: String,
    client: String,
    currency: String,
    owed: i64,
    payments: Vec<Payment>,
}

/// The file's text: UTF-8, else Windows-1250, as banks in the region write.
fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1250.decode(bytes).0.into_owned(),
    }
}

fn norm(header: &str) -> String {
    header.trim().trim_end_matches(':').trim().to_lowercase()
}

/// Which roles the headers name, in the order they are claimed, so no column has two.
fn named(headers: &[String]) -> Columns {
    let mut used: Vec<usize> = Vec::new();
    let take = |test: &dyn Fn(&str) -> bool, used: &mut Vec<usize>| {
        let i = headers
            .iter()
            .enumerate()
            .find(|(i, h)| !used.contains(i) && test(&norm(h)))
            .map(|(i, _)| i)?;
        used.push(i);
        Some(i as u32)
    };
    let has = |h: &str, stems: &[&str]| stems.iter().any(|s| h.contains(s));
    let date = take(
        &|h| {
            has(h, &["date", "datum"])
                && !has(h, &["valut", "value date"])
                && !h.starts_with("datum valute")
        },
        &mut used,
    )
    .or_else(|| take(&|h| has(h, &["date", "datum"]), &mut used));
    let currency = take(
        &|h| h == "currency" || h == "valuta" || h == "ccy",
        &mut used,
    );
    let credit = take(
        &|h| {
            has(
                h,
                &[
                    "credit",
                    "money in",
                    "paid in",
                    "incoming",
                    "potražuje",
                    "potrazuje",
                    "uplata",
                    "priliv",
                    "u korist",
                ],
            )
        },
        &mut used,
    );
    let amount = take(&|h| has(h, &["amount", "iznos", "value", "sum"]), &mut used);
    let payer = take(
        &|h| {
            has(
                h,
                &[
                    "payer",
                    "counterpart",
                    "sender",
                    "nalogodav",
                    "platilac",
                    "uplatilac",
                    "naziv",
                    "name",
                    "partner",
                ],
            )
        },
        &mut used,
    );
    let mut text = Vec::new();
    while let Some(i) = take(
        &|h| {
            has(
                h,
                &[
                    "descr",
                    "refer",
                    "purpose",
                    "memo",
                    "detail",
                    "narrative",
                    "remittance",
                    "opis",
                    "svrha",
                    "poziv",
                    "napomena",
                ],
            )
        },
        &mut used,
    ) {
        text.push(i);
    }
    text.sort_unstable();
    Columns {
        header: 0,
        date,
        amount,
        credit,
        text,
        payer,
        currency,
        date_order: "dmy".into(),
        account_currency: String::new(),
    }
}

/// An amount as banks write it, in minor units of `currency`: `1.234,56`, `1,234.56`, `1 234,5`,
/// `-12,00`, `(12.00)`, `EUR 12.00`. A separator followed by more digits than the currency has
/// decimals groups thousands.
pub fn amount(text: &str, currency: &str) -> Option<i64> {
    let t = text.trim();
    let negative =
        t.starts_with('-') || t.ends_with('-') || (t.starts_with('(') && t.ends_with(')'));
    let kept: String = t
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    if kept.is_empty() || !kept.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    // Anything else must be a sign, a space, a bracket or a currency's letters.
    if t.chars().any(|c| {
        !(c.is_ascii_digit()
            || matches!(c, '.' | ',' | '-' | '+' | '(' | ')' | ' ' | '\u{a0}' | '\'')
            || c.is_alphabetic())
    }) || t.chars().filter(|c| c.is_alphabetic()).count() > 3
    {
        return None;
    }
    let digits = crate::money::minor_digits(currency) as usize;
    let (whole, frac) = match kept.rfind(['.', ',']) {
        Some(i) => {
            let after = &kept[i + 1..];
            let sep = kept.as_bytes()[i] as char;
            let other_before = kept[..i].contains(if sep == '.' { ',' } else { '.' });
            let repeated = kept[..i].contains(sep);
            if (after.len() <= digits && after.len() != 3 && !repeated)
                || (other_before && after.len() <= digits)
            {
                (kept[..i].to_owned(), after.to_owned())
            } else {
                (kept.clone(), String::new())
            }
        }
        None => (kept.clone(), String::new()),
    };
    let whole: String = whole.chars().filter(char::is_ascii_digit).collect();
    if frac.len() > digits || (whole.is_empty() && frac.is_empty()) {
        return None;
    }
    let value: i64 = format!(
        "{}{frac:0<digits$}",
        if whole.is_empty() { "0" } else { &whole }
    )
    .parse()
    .ok()?;
    Some(if negative { -value } else { value })
}

/// A date as banks write it: `05.12.2026`, `05.12.2026.`, `2026-12-05`, `20261205`, with the
/// day and month in `order` (`dmy` or `mdy`) unless the year comes first; a time after it is left.
pub fn date(text: &str, order: &str) -> Option<NaiveDate> {
    let t = text.split_whitespace().next()?.trim_end_matches('.');
    if t.len() == 8 && t.chars().all(|c| c.is_ascii_digit()) {
        return NaiveDate::parse_from_str(t, "%Y%m%d").ok();
    }
    let parts: Vec<u32> = t
        .split(['.', '-', '/'])
        .map(|p| p.trim().parse().ok())
        .collect::<Option<_>>()?;
    let [a, b, c] = parts[..] else {
        return None;
    };
    let (y, m, d) = if a > 999 {
        (a, b, c)
    } else if order == "mdy" {
        (c, a, b)
    } else {
        (c, b, a)
    };
    let y = if y < 100 { y + 2000 } else { y };
    NaiveDate::from_ymd_opt(y as i32, m, d)
}

/// `dmy` unless some date can only be month first.
fn date_order(values: &[String]) -> String {
    let parts = |v: &str| -> Option<(u32, u32)> {
        let t = v.split_whitespace().next()?;
        let mut p = t.split(['.', '-', '/']);
        let a: u32 = p.next()?.trim().parse().ok()?;
        let b: u32 = p.next()?.trim().parse().ok()?;
        (a <= 999).then_some((a, b))
    };
    let pairs: Vec<_> = values.iter().filter_map(|v| parts(v)).collect();
    if pairs.iter().any(|(a, _)| *a > 12) {
        "dmy".into()
    } else if pairs.iter().any(|(_, b)| *b > 12) {
        "mdy".into()
    } else {
        "dmy".into()
    }
}

/// Letters and digits only, in capitals, as runs: `Faktura EX-02/26` → FAKTURA, EX, 02, 26.
fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_uppercase)
        .collect()
}

/// `number` is in `text`, however its parts are separated: EX-02/26, EX 02 26, EX0226.
fn names(text: &[String], number: &str) -> bool {
    let want: String = tokens(number).concat();
    if want.len() < 3 {
        return false;
    }
    for i in 0..text.len() {
        let mut joined = String::new();
        for t in &text[i..] {
            joined.push_str(t);
            if joined == want {
                return true;
            }
            if joined.len() >= want.len() || !want.starts_with(&joined) {
                break;
            }
        }
    }
    false
}

/// The payer is the client: one's words are all in the other's.
fn same_party(payer: &str, client: &str) -> bool {
    let (p, c) = (tokens(payer), tokens(client));
    !p.is_empty()
        && !c.is_empty()
        && (p.iter().all(|w| c.contains(w)) || c.iter().all(|w| p.contains(w)))
}

fn candidates(vault: &Vault) -> Result<Vec<Candidate>> {
    let credits = payments::credits(vault)?;
    let mut out = Vec::new();
    for path in paths(vault)? {
        let Ok(Some(inv)) = vault.load::<Invoice>(&path) else {
            continue;
        };
        if inv.is_credit_note()
            || inv.is_quote()
            || !matches!(inv.state(), "sent" | "partially_paid" | "paid")
        {
            continue;
        }
        let Some(number) = inv.number.clone() else {
            continue;
        };
        let credited = payments::credited_from(&credits, &inv);
        out.push(Candidate {
            path: path.to_string(),
            client: inv
                .snapshot
                .as_ref()
                .map(|s| s.to.name.clone())
                .filter(|n| !n.is_empty())
                .or_else(|| inv.client.clone())
                .unwrap_or_default(),
            currency: inv.currency.clone().unwrap_or_default(),
            owed: payments::owed(&inv, credited),
            payments: inv.payments.clone(),
            number,
        });
    }
    out.sort_by(|a, b| a.number.cmp(&b.number));
    Ok(out)
}

/// A payment `c` has for this row already: that day, that amount (or that much received).
fn recorded(c: &Candidate, row: &BankRow) -> bool {
    c.payments.iter().any(|p| {
        p.date == row.date
            && if c.currency == row.currency {
                p.amount == row.amount
            } else {
                p.received == Some(row.amount)
                    && p.received_currency.as_deref() == Some(row.currency.as_str())
            }
    })
}

/// Reads `bytes`, a bank's CSV, and matches its money in to invoices. `columns`: as chosen, else
/// found by name; `choices`: a row's line to the invoice path it pays as chosen, empty for none.
pub fn read(
    vault: &Vault,
    bytes: &[u8],
    name: &str,
    columns: Option<Columns>,
    choices: &BTreeMap<u32, String>,
    _today: NaiveDate,
) -> Result<Statement> {
    let text = decode(bytes);
    let recs = records(&text);
    let mut cands = candidates(vault)?;
    let columns = match columns {
        Some(c) => c,
        None => {
            // The first of the first lines naming a date and an amount is the header.
            let found = recs.iter().take(20).enumerate().find_map(|(i, (_, r))| {
                let c = named(r);
                (c.date.is_some() && (c.amount.is_some() || c.credit.is_some())).then_some(
                    Columns {
                        header: i as u32,
                        ..c
                    },
                )
            });
            let mut c = found
                .unwrap_or_else(|| named(&recs.first().map(|r| r.1.clone()).unwrap_or_default()));
            if let Some(d) = c.date {
                let values: Vec<String> = recs
                    .iter()
                    .skip(c.header as usize + 1)
                    .filter_map(|(_, r)| r.get(d as usize).cloned())
                    .collect();
                c.date_order = date_order(&values);
            }
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for o in cands.iter().filter(|o| o.owed > 0) {
                *counts.entry(o.currency.as_str()).or_default() += 1;
            }
            c.account_currency = counts
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0)))
                .map_or_else(|| "EUR".into(), |(c, _)| c.to_owned());
            c
        }
    };
    let headers = recs
        .get(columns.header as usize)
        .map(|(_, r)| r.iter().map(|h| h.trim().to_owned()).collect())
        .unwrap_or_default();
    let open = cands
        .iter()
        .filter(|c| c.owed > 0)
        .map(|c| OpenInvoice {
            path: c.path.clone(),
            number: c.number.clone(),
            client: c.client.clone(),
            owed: c.owed,
            currency: c.currency.clone(),
        })
        .collect();
    let mut statement = Statement {
        name: name.to_owned(),
        headers,
        columns: columns.clone(),
        rows: Vec::new(),
        open,
        problem: None,
    };
    let (Some(date_col), Some(money_col)) = (columns.date, columns.credit.or(columns.amount))
    else {
        statement.problem =
            Some("Choose the columns that hold the date and the amount of money in.".into());
        return Ok(statement);
    };
    let get = |r: &Vec<String>, i: Option<u32>| {
        i.and_then(|i| r.get(i as usize))
            .map(|s| s.trim().to_owned())
            .unwrap_or_default()
    };
    // Which row paid an invoice in full, by its path.
    let mut paid_by: HashMap<String, u32> = HashMap::new();
    for (line, r) in recs.iter().skip(columns.header as usize + 1) {
        if r.iter().all(|v| v.trim().is_empty()) {
            continue;
        }
        let raw = get(r, Some(money_col));
        if raw.is_empty() {
            continue; // money out, in its own column
        }
        let currency = Some(get(r, columns.currency).to_uppercase())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| columns.account_currency.trim().to_uppercase());
        let mut row = BankRow {
            line: *line,
            date: get(r, Some(date_col)),
            amount: 0,
            currency: currency.clone(),
            payer: get(r, columns.payer),
            text: columns
                .text
                .iter()
                .map(|i| get(r, Some(*i)))
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
            invoice: None,
            number: None,
            how: None,
            pays: 0,
            pays_currency: None,
            received: None,
            received_currency: None,
            note: None,
            already: None,
            problem: None,
        };
        match amount(&raw, &currency) {
            Some(a) if a > 0 => row.amount = a,
            Some(_) => continue, // money out
            None => row.problem = Some(format!("\"{raw}\" isn't an amount.")),
        }
        match date(&row.date, &columns.date_order) {
            Some(d) => row.date = d.to_string(),
            None => {
                row.problem.get_or_insert(format!(
                    "\"{}\" isn't a date. If it's month first, change the order of a date's parts.",
                    row.date
                ));
            }
        }
        if row.problem.is_none() {
            settle(&mut row, &mut cands, choices.get(line), &mut paid_by);
        }
        statement.rows.push(row);
    }
    Ok(statement)
}

/// Picks the invoice `row` pays, and what is recorded on it.
fn settle(
    row: &mut BankRow,
    cands: &mut [Candidate],
    choice: Option<&String>,
    paid_by: &mut HashMap<String, u32>,
) {
    let words = tokens(&row.text);
    let chosen = choice.is_some();
    let index = match choice {
        Some(path) if path.is_empty() => return,
        Some(path) => cands.iter().position(|c| &c.path == path),
        None => {
            let by_number: Vec<usize> = (0..cands.len())
                .filter(|&i| names(&words, &cands[i].number))
                .collect();
            match by_number[..] {
                [i] => {
                    row.how = Some("number".into());
                    Some(i)
                }
                [_, _, ..] => {
                    let list: Vec<_> = by_number
                        .iter()
                        .map(|&i| cands[i].number.as_str())
                        .collect();
                    row.problem = Some(format!("Names {}: choose one.", list.join(" and ")));
                    return;
                }
                [] => {
                    if let Some(i) = (0..cands.len()).find(|&i| recorded(&cands[i], row)) {
                        Some(i)
                    } else {
                        let same: Vec<usize> = (0..cands.len())
                            .filter(|&i| {
                                cands[i].currency == row.currency && cands[i].owed == row.amount
                            })
                            .collect();
                        let one = match same[..] {
                            [i] => Some(i),
                            [] => None,
                            _ => {
                                let theirs: Vec<usize> = same
                                    .iter()
                                    .copied()
                                    .filter(|&i| same_party(&row.payer, &cands[i].client))
                                    .collect();
                                (theirs.len() == 1).then(|| theirs[0])
                            }
                        };
                        if one.is_some() {
                            row.how = Some("amount".into());
                        }
                        one
                    }
                }
            }
        }
    };
    let Some(i) = index else {
        return;
    };
    if chosen {
        row.how = Some("chosen".into());
    }
    let c = &mut cands[i];
    if recorded(c, row) {
        row.invoice = Some(c.path.clone());
        row.number = Some(c.number.clone());
        row.already = Some(c.number.clone());
        row.how = row.how.take().or(Some("amount".into()));
        return;
    }
    if c.owed == 0 {
        row.problem = Some(match paid_by.get(&c.path) {
            Some(line) => format!("Line {line} pays {} in full already.", c.number),
            None => format!("{} is paid already.", c.number),
        });
        if chosen {
            row.invoice = Some(c.path.clone());
            row.number = Some(c.number.clone());
        } else {
            row.how = None;
        }
        return;
    }
    row.invoice = Some(c.path.clone());
    row.number = Some(c.number.clone());
    row.pays_currency = Some(c.currency.clone());
    if c.currency == row.currency {
        row.pays = row.amount.min(c.owed);
        if row.amount > c.owed {
            row.note = Some(format!(
                "{} {cur} more than owed arrived; {} {cur} is recorded.",
                money(row.amount - c.owed, &c.currency),
                money(c.owed, &c.currency),
                cur = c.currency
            ));
        }
    } else {
        row.pays = c.owed;
        row.received = Some(row.amount);
        row.received_currency = Some(row.currency.clone());
    }
    c.owed -= row.pays;
    if c.owed == 0 {
        paid_by.insert(c.path.clone(), row.line);
    }
}

/// Copies the statement to `payments/<year>/<name>`, or `<name>-2` and on when another file has
/// that name; the same file is kept once.
fn keep(vault: &Vault, bytes: &[u8], name: &str, year: i32) -> Result<String> {
    let base = std::path::Path::new(name).file_name().map_or_else(
        || "statement.csv".to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let (stem, ext) = match base.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_owned(), format!(".{e}")),
        _ => (base.clone(), String::new()),
    };
    for n in 1.. {
        let file = if n == 1 {
            base.clone()
        } else {
            format!("{stem}-{n}{ext}")
        };
        let path = VaultPath::new(&format!("{ROOT}/{year}/{file}"))?;
        match vault.store().read_bytes(&path)? {
            Some(have) if have == bytes => return Ok(path.to_string()),
            Some(_) => continue,
            None => {
                vault.store().write_bytes(&path, bytes)?;
                return Ok(path.to_string());
            }
        }
    }
    unreachable!("a free name is always found")
}

/// Records the rows `read` matches (with `columns` and `choices` as in it), each as a payment by
/// hand would be, with the statement kept in the vault as their proof.
pub fn record(
    vault: &Vault,
    bytes: &[u8],
    name: &str,
    columns: Option<Columns>,
    choices: &BTreeMap<u32, String>,
    now: &str,
    today: NaiveDate,
) -> Result<Recorded> {
    let statement = read(vault, bytes, name, columns, choices, today)?;
    if let Some(problem) = statement.problem {
        return Err(VaultError::Invalid {
            path: name.to_owned(),
            message: problem,
        });
    }
    let to_record: Vec<&BankRow> = statement
        .rows
        .iter()
        .filter(|r| r.invoice.is_some() && r.already.is_none() && r.problem.is_none() && r.pays > 0)
        .collect();
    let mut done = Recorded {
        recorded: 0,
        proof: String::new(),
        failed: Vec::new(),
    };
    if to_record.is_empty() {
        return Ok(done);
    }
    let year = to_record
        .iter()
        .filter_map(|r| NaiveDate::parse_from_str(&r.date, "%Y-%m-%d").ok())
        .map(|d| d.year())
        .min()
        .unwrap_or(today.year());
    done.proof = keep(vault, bytes, name, year)?;
    for row in to_record {
        let path = row.invoice.clone().unwrap_or_default();
        let base = vault
            .store()
            .read(&VaultPath::new(&path)?)?
            .map(|t| revision(&t))
            .unwrap_or_default();
        let note = if row.text.is_empty() {
            &row.payer
        } else {
            &row.text
        };
        let payment = NewPayment {
            date: row.date.clone(),
            amount: Some(row.pays),
            method: Some("bank".into()),
            note: Some(note.clone()),
            received: row.received,
            received_currency: row.received_currency.clone(),
            proof: Some(done.proof.clone()),
        };
        match payments::record(vault, &path, &base, payment, now, today) {
            Ok(InvoiceSave::Saved { .. }) => done.recorded += 1,
            Ok(InvoiceSave::ChangedOnDisk) => done.failed.push(RowFailure {
                line: row.line,
                message: "The invoice changed while recording. Import the statement again.".into(),
            }),
            Err(e) => done.failed.push(RowFailure {
                line: row.line,
                message: e.to_string(),
            }),
        }
    }
    Ok(done)
}
