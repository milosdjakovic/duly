//! Quotes (#7): an invoice file with `kind = "quote"` in `quotes/<id>.toml`. Drafted, saved,
//! numbered and sent through `crate::invoices` like an invoice, in its own number series
//! (`numbering::plan_quote`), and the file stays where it is. Then accepted, declined, or turned
//! into an invoice draft. Never owed: nothing that counts invoices reads `quotes/`.
//! Format: docs/vault-format/invoice.md; behaviour: docs/product/behaviour/quotes.md.

use chrono::NaiveDate;
use serde::Serialize;

use crate::invoices::{self, InvoiceFile, InvoiceSave};
use crate::model::Invoice;
use crate::numbering::Issued;
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// One row of the quote list.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct QuoteCard {
    pub path: String,
    pub number: Option<String>,
    /// `draft`, `sent`, `accepted`, `declined` or `invoiced`.
    pub status: String,
    /// Sent, neither accepted nor declined, and past its Valid until date.
    pub expired: bool,
    pub client_name: String,
    pub client: Option<String>,
    pub identity: Option<String>,
    pub issue_date: Option<String>,
    pub valid_until: Option<String>,
    #[specta(type = f64)]
    pub total: i64,
    pub currency: Option<String>,
    /// Why the file can't be used, if it can't.
    pub problem: Option<String>,
}

/// What Make invoice did.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Made {
    /// The invoice draft, and the quote, now invoiced.
    Made {
        draft: Box<InvoiceFile>,
        quote: Box<InvoiceFile>,
    },
    ChangedOnDisk,
}

/// Every quote file.
fn paths(vault: &Vault) -> Result<Vec<VaultPath>> {
    crate::records::toml_files(vault, &VaultPath::fixed(Invoice::QUOTES))
}

/// Every numbered quote, for the next number. A file that can't be read stops numbering rather
/// than risk a number twice.
pub(crate) fn numbered(vault: &Vault) -> Result<Vec<Issued>> {
    let mut out = Vec::new();
    for path in paths(vault)? {
        let Some(q) = vault.load::<Invoice>(&path)? else {
            continue;
        };
        if let (Some(number), Some(identity)) = (q.number, q.identity) {
            out.push(Issued {
                identity,
                number,
                numbering: q.numbering,
                issue_date: q.issue_date.as_deref().and_then(invoices::compute::date),
            });
        }
    }
    Ok(out)
}

/// Sent, not answered, and its last valid day has passed.
pub fn expired(q: &Invoice, today: NaiveDate) -> bool {
    q.state() == "sent"
        && q.valid_until
            .as_deref()
            .and_then(invoices::compute::date)
            .is_some_and(|d| d < today)
}

/// Every quote: drafts first, then the latest issued first.
pub fn list(vault: &Vault, today: NaiveDate) -> Result<Vec<QuoteCard>> {
    let mut cards = Vec::new();
    for path in paths(vault)? {
        let card = match vault.load::<Invoice>(&path) {
            Ok(Some(q)) => {
                // A draft follows the records: its total, currency and dates are worked out.
                let (computed, problem) = match invoices::preview(vault, &q, today) {
                    Ok(c) => (Some(c), None),
                    Err(e) => (None, Some(e.to_string())),
                };
                let client_name = match (&q.snapshot, &computed) {
                    (Some(s), _) if !q.is_draft() => s.to.name.clone(),
                    (_, Some(c)) if !c.to.name.is_empty() => c.to.name.clone(),
                    _ => q.client.clone().unwrap_or_default(),
                };
                QuoteCard {
                    path: path.to_string(),
                    number: q.number.clone(),
                    status: q.state().to_owned(),
                    expired: expired(&q, today),
                    client_name,
                    client: q.client.clone(),
                    identity: q.identity.clone(),
                    issue_date: computed.as_ref().map(|c| c.issue_date.clone()),
                    valid_until: computed.as_ref().and_then(|c| c.due_date.clone()),
                    total: computed.as_ref().map_or(0, |c| c.totals.total),
                    currency: computed.and_then(|c| c.currency),
                    problem,
                }
            }
            Ok(None) => continue,
            Err(e) => QuoteCard {
                path: path.to_string(),
                number: None,
                status: String::new(),
                expired: false,
                client_name: String::new(),
                client: None,
                identity: None,
                issue_date: None,
                valid_until: None,
                total: 0,
                currency: None,
                problem: Some(e.to_string()),
            },
        };
        cards.push(card);
    }
    cards.sort_by(|a, b| {
        let key = |c: &QuoteCard| (c.status != "draft", std::cmp::Reverse(c.issue_date.clone()));
        key(a).cmp(&key(b)).then_with(|| a.path.cmp(&b.path))
    });
    Ok(cards)
}

/// A new quote for `client` (none: chosen in the editor), `quotes/<day>-<client>.toml`.
pub fn new_draft(
    vault: &Vault,
    client: Option<&str>,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceFile> {
    let base = format!(
        "{}-{}",
        invoices::compute::iso(today),
        client.unwrap_or("quote")
    );
    let taken: Vec<String> = paths(vault)?
        .iter()
        .filter_map(|p| {
            p.file_name()
                .map(|n| n.trim_end_matches(".toml").to_owned())
        })
        .collect();
    let id = crate::records::unique(&crate::records::word(&base, '-', "quote"), &taken, '-');
    let q = Invoice {
        kind: Some("quote".into()),
        status: "draft".into(),
        client: client.map(str::to_owned),
        history: vec![invoices::event(now, "created", None)],
        ..Default::default()
    };
    let path = Invoice::quote_path(&id)?;
    vault.save(&path, &q)?;
    invoices::load(vault, path.as_str(), today)
}

/// The quote at `path` as stored, if `base` is still its revision; refuses anything but a quote.
fn current(vault: &Vault, path: &str, base: &str) -> Result<Option<(VaultPath, Invoice)>> {
    let p = invoices::parse_doc(path)?;
    let Some((q, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if !q.is_quote() {
        return Err(refuse(path, "This isn't a quote."));
    }
    if crate::records::revision(&text) != base {
        return Ok(None);
    }
    Ok(Some((p, q)))
}

fn refuse(path: &str, message: &str) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message: message.to_owned(),
    }
}

/// Marks a sent quote `accepted` or `declined` (either can be changed to the other).
pub fn answer(
    vault: &Vault,
    path: &str,
    base: &str,
    accepted: bool,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let Some((p, mut q)) = current(vault, path, base)? else {
        return Ok(InvoiceSave::ChangedOnDisk);
    };
    if !matches!(q.state(), "sent" | "accepted" | "declined") {
        return Err(refuse(
            path,
            if q.is_draft() {
                "Send the quote first."
            } else {
                "This quote is invoiced already."
            },
        ));
    }
    let status = if accepted { "accepted" } else { "declined" };
    if q.status != status {
        q.status = status.into();
        q.history.push(invoices::event(now, status, None));
        vault.save(&p, &q)?;
    }
    Ok(InvoiceSave::Saved {
        file: Box::new(invoices::load(vault, path, today)?),
    })
}

/// An invoice draft from a sent quote: its client, company, currency, tax, lines, notes and blocks.
/// The quote becomes `invoiced`, its history naming the draft; the draft names the quote.
pub fn make_invoice(
    vault: &Vault,
    path: &str,
    base: &str,
    now: &str,
    today: NaiveDate,
) -> Result<Made> {
    let Some((p, mut q)) = current(vault, path, base)? else {
        return Ok(Made::ChangedOnDisk);
    };
    if !matches!(q.state(), "sent" | "accepted" | "invoiced") {
        return Err(refuse(
            path,
            if q.is_draft() {
                "Send the quote first: an invoice is made from a sent quote."
            } else {
                "This quote was declined. Mark it accepted first."
            },
        ));
    }
    let file = invoices::new_draft(vault, q.client.as_deref(), now, today)?;
    let lines = q
        .lines
        .iter()
        .map(|l| crate::model::Line {
            // The code as it was named or worked out; its rate follows the code now.
            tax: l.tax.as_ref().map(|t| crate::model::LineTax {
                code: t.code.clone(),
                ..Default::default()
            }),
            ..l.clone()
        })
        .collect();
    let draft = Invoice {
        identity: q.identity.clone(),
        currency: q.currency.clone(),
        tax: q.tax.clone(),
        period: q.period.clone(),
        notes: q.notes.clone(),
        tags: q.tags.clone(),
        mode: q.mode.clone(),
        lines,
        add_blocks: q.add_blocks.clone(),
        exclude_blocks: q.exclude_blocks.clone(),
        // Text written for the quote only; the others come back as blocks of the client's.
        blocks: q
            .blocks
            .iter()
            .filter(|b| b.slug.is_empty())
            .cloned()
            .collect(),
        quote: q.number.clone(),
        ..file.invoice.clone()
    };
    let draft = match invoices::save(vault, &file.path, draft, &file.revision, now, today)? {
        InvoiceSave::Saved { file } => file,
        InvoiceSave::ChangedOnDisk => return Ok(Made::ChangedOnDisk),
    };
    q.status = "invoiced".into();
    q.history
        .push(invoices::event(now, "invoiced", Some(draft.path.clone())));
    vault.save(&p, &q)?;
    Ok(Made::Made {
        draft,
        quote: Box::new(invoices::load(vault, path, today)?),
    })
}

#[cfg(test)]
mod tests;
