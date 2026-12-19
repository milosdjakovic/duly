//! Several drafts sent at once (F013): one email with all their PDFs, or one email each. Each
//! invoice goes through the steps a single one does (number, PDF saved, email, marked sent), in
//! the order of their periods, so numbers follow the weeks.

use std::path::Path;

use chrono::NaiveDate;
use serde::Serialize;

use super::fail;
use super::invoice::{self, EmailMessage, InvoiceEmail};
use super::outgoing::Outgoing;
use super::secrets::Secrets;
use super::send::{self, Prepared};
use crate::invoices::{self, IssueResult, Loaded};
use crate::model::{EmailAccount, Invoice};
use crate::records::revision;
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// How one invoice of a batch went.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct SentOne {
    pub path: String,
    pub number: Option<String>,
    /// Why it wasn't sent; none when it was.
    pub problem: Option<String>,
    /// Sent, but something to know: its copy in Sent didn't save (MAIL-18).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One email for several invoices, ready to go: their paths and saved PDFs.
pub struct Together {
    pub items: Vec<(String, String)>,
    pub account: EmailAccount,
    pub email: Outgoing,
}

fn load(vault: &Vault, path: &str) -> Result<(Invoice, String)> {
    vault
        .load_with_text::<Invoice>(&VaultPath::new(path)?)?
        .ok_or_else(|| VaultError::NotFound {
            path: path.to_owned(),
        })
}

/// The invoices at `paths` in the order they're numbered in: by period, then as given.
pub fn ordered(vault: &Vault, paths: &[String]) -> Result<Vec<(String, Invoice)>> {
    let mut out = Vec::new();
    for (i, p) in paths.iter().enumerate() {
        let (inv, _) = load(vault, p)?;
        out.push((i, p.clone(), inv));
    }
    out.sort_by(|a, b| {
        let start = |x: &Invoice| x.period.as_ref().map(|p| p.start.clone());
        (start(&a.2), a.0).cmp(&(start(&b.2), b.0))
    });
    Ok(out.into_iter().map(|(_, p, inv)| (p, inv)).collect())
}

/// Why a step stopped, in words.
pub fn why(stop: &IssueResult) -> String {
    match stop {
        IssueResult::Needs { .. } => {
            "It needs a first number or a prefix: send one invoice of this series by itself first."
                .into()
        }
        IssueResult::Problem { message } | IssueResult::NotSent { message, .. } => message.clone(),
        IssueResult::ChangedOnDisk => {
            "It changed on disk meanwhile: open it and send it again.".into()
        }
        IssueResult::Issued { .. }
        | IssueResult::SentNoCopy { .. }
        | IssueResult::Prepared { .. } => String::new(),
    }
}

fn same_client(list: &[(String, Invoice)]) -> Result<()> {
    let Some((_, first)) = list.first() else {
        return Err(fail("Choose the invoices to send."));
    };
    if list
        .iter()
        .any(|(_, i)| i.client != first.client || i.identity != first.identity)
    {
        return Err(fail(
            "One email goes to one client: choose invoices for the same client and company.",
        ));
    }
    if let Some((p, _)) = list.iter().find(|(_, i)| i.state() != "draft") {
        return Err(fail(format!(
            "{p} isn't a draft: only drafts are sent here."
        )));
    }
    Ok(())
}

/// The email for several drafts of one client: the first one's recipients and account, with a
/// subject and text for all of them. Everything can be changed before sending.
pub fn compose_together(
    vault: &Vault,
    secrets: &dyn Secrets,
    paths: &[String],
    today: NaiveDate,
) -> Result<InvoiceEmail> {
    let list = ordered(vault, paths)?;
    same_client(&list)?;
    let first = &list[0].1;
    let mut e = invoice::compose(vault, secrets, first, today)?;
    let loaded = Loaded::read(vault, first)?;
    // As the template's subject has it: the company's name on its invoices.
    let company = loaded
        .identity
        .as_ref()
        .map(|(_, i)| i.name.clone())
        .unwrap_or_default();
    // The client's language and date format, as each invoice's own email has them (#10).
    let style = crate::pdf::invoice::style(first, &loaded);
    let serbian = crate::language::is_serbian(&style.language);
    let show = |d: &str| invoices::compute::date(d).map(|d| style.date(d));
    let start = list
        .iter()
        .filter_map(|(_, i)| i.period.as_ref())
        .map(|p| p.start.as_str())
        .min();
    let end = list
        .iter()
        .filter_map(|(_, i)| i.period.as_ref())
        .map(|p| p.end.as_str())
        .max();
    let range = start.and_then(show).zip(end.and_then(show)).map(|(a, b)| {
        if serbian {
            format!("{a} – {b}")
        } else {
            format!("{a} to {b}")
        }
    });
    let n = list.len();
    let (e_subject, e_body) = if serbian {
        let what = if n == 1 {
            "fakturu".to_owned()
        } else {
            format!("fakture ({n})")
        };
        (
            match &range {
                Some(r) => format!("Fakture – {company}, {r}"),
                None => format!("Fakture – {company}"),
            },
            match &range {
                Some(r) => {
                    format!(
                        "Poštovani,\n\nu prilogu šaljem {what} za period {r}.\n\nSrdačan pozdrav,\n{company}\n"
                    )
                }
                None => format!(
                    "Poštovani,\n\nu prilogu šaljem {what}.\n\nSrdačan pozdrav,\n{company}\n"
                ),
            },
        )
    } else {
        let what = if n == 1 {
            "invoice".to_owned()
        } else {
            format!("{n} invoices")
        };
        (
            match &range {
                Some(r) => format!("Invoices from {company} for {r}"),
                None => format!("Invoices from {company}"),
            },
            match &range {
                Some(r) => {
                    format!(
                        "Hello,\n\nAttached are the {what} for {r}.\n\nKind regards,\n{company}\n"
                    )
                }
                None => format!("Hello,\n\nAttached are the {what}.\n\nKind regards,\n{company}\n"),
            },
        )
    };
    e.subject = e_subject.trim().to_owned();
    e.body = e_body;
    e.warnings.clear();
    Ok(e)
}

/// Sends the email: the account's server in the app, a test server in tests.
pub type Sender<'a> =
    &'a (dyn Fn(&EmailAccount, &Outgoing) -> std::result::Result<super::Delivered, String> + Sync);

const NOT_REACHED: &str =
    "Not sent: the ones before it stopped the email. Send it from the invoice.";

fn number_of(vault: &Vault, path: &str) -> Option<String> {
    load(vault, path).ok().and_then(|(i, _)| i.number)
}

/// Numbers each draft (in the order of their periods), saves its PDF and builds one email with
/// all of them. `Err(rows)`: it stopped; each chosen draft says where it was left.
#[allow(clippy::too_many_arguments)]
pub fn prepare_together(
    vault: &Vault,
    vault_dir: &Path,
    secrets: &dyn Secrets,
    paths: &[String],
    message: &EmailMessage,
    now: &str,
    today: NaiveDate,
) -> Result<std::result::Result<Box<Together>, Vec<SentOne>>> {
    let list = ordered(vault, paths)?;
    same_client(&list)?;
    let account = send::checked(vault, secrets, &list[0].1, message)?;
    let mut items: Vec<(String, String)> = Vec::new();
    let mut parts = Vec::new();
    // Stops: those numbered so far stay numbered, the one that stopped says why, the rest wait.
    let stopped =
        |items: &[(String, String)], at: usize, path: &str, number: Option<String>, why: String| {
            let mut rows: Vec<SentOne> = items
                .iter()
                .map(|(p, _)| SentOne {
                    path: p.clone(),
                    number: number_of(vault, p),
                    problem: Some(format!(
                        "Numbered, not sent: {} stopped the email. Send it from the invoice.",
                        number.clone().unwrap_or_else(|| "another invoice".into())
                    )),
                    note: None,
                })
                .collect();
            rows.push(SentOne {
                path: path.to_owned(),
                number,
                problem: Some(why),
                note: None,
            });
            rows.extend(list[at + 1..].iter().map(|(p, _)| SentOne {
                path: p.clone(),
                number: None,
                problem: Some(NOT_REACHED.into()),
                note: None,
            }));
            rows
        };
    for (at, (path, _)) in list.iter().enumerate() {
        let text = match load(vault, path) {
            Ok((_, text)) => text,
            Err(e) => return Ok(Err(stopped(&items, at, path, None, e.to_string()))),
        };
        let numbered_at =
            match invoices::numbered_for_send(vault, path, &revision(&text), None, now, today) {
                Ok(Ok((p, _))) => p,
                Ok(Err(stop)) => return Ok(Err(stopped(&items, at, path, None, why(&stop)))),
                Err(e) => return Ok(Err(stopped(&items, at, path, None, e.to_string()))),
            };
        let numbered = match load(vault, &numbered_at) {
            Ok((inv, _)) => inv,
            Err(e) => return Ok(Err(stopped(&items, at, &numbered_at, None, e.to_string()))),
        };
        match send::pdf_for(vault, vault_dir, &numbered, today) {
            Ok((saved, part)) => {
                items.push((numbered_at, saved));
                parts.push(part);
            }
            Err(e) => {
                return Ok(Err(stopped(
                    &items,
                    at,
                    &numbered_at,
                    numbered.number.clone(),
                    format!("It has its number, but its PDF couldn't be saved: {e}"),
                )));
            }
        }
    }
    let first = match items.first().map(|(p, _)| load(vault, p)) {
        Some(Ok((inv, _))) => inv,
        _ => return Err(fail("Choose the invoices to send.")),
    };
    match invoice::outgoing(vault, &first, &account, message, parts) {
        Ok(email) => Ok(Ok(Box::new(Together {
            items,
            account,
            email,
        }))),
        Err(e) => Ok(Err(items
            .iter()
            .map(|(p, _)| SentOne {
                path: p.clone(),
                number: number_of(vault, p),
                problem: Some(format!(
                    "Numbered, not sent: the email couldn't be built: {e}"
                )),
                note: None,
            })
            .collect())),
    }
}

/// After the server took the email: marks each invoice in it sent. One that can't be marked says
/// so in its row; the others are still marked (the email went, so nothing is sent again).
pub fn record_together(
    vault: &Vault,
    t: &Together,
    sent: &super::Delivered,
    now: &str,
    today: NaiveDate,
) -> Vec<SentOne> {
    let message_id = sent.id.as_str();
    t.items
        .iter()
        .map(|(path, pdf)| {
            match send::record_one(vault, path, pdf, &t.email, message_id, now, today) {
                Ok(r) => row(path, &send::with_copy(r, sent.copy_problem.clone())),
                Err(e) => SentOne {
                    path: path.clone(),
                    number: number_of(vault, path),
                    problem: Some(format!(
                        "The email went, but it couldn't be marked sent: {e}. Use I sent it myself."
                    )),
                    note: None,
                },
            }
        })
        .collect()
}

/// The server refused the email: every invoice in it stays numbered, not sent.
pub fn not_sent_together(vault: &Vault, t: &Together, error: &str) -> Vec<SentOne> {
    t.items
        .iter()
        .map(|(path, _)| SentOne {
            path: path.clone(),
            number: number_of(vault, path),
            problem: Some(format!(
                "It has its number and its PDF is saved, but the email didn't go: {error}"
            )),
            note: None,
        })
        .collect()
}

/// "One email with all of them", start to end.
#[allow(clippy::too_many_arguments)]
pub fn send_together(
    vault: &Vault,
    vault_dir: &Path,
    secrets: &dyn Secrets,
    paths: &[String],
    message: &EmailMessage,
    sender: Sender,
    now: &str,
    today: NaiveDate,
) -> Result<Vec<SentOne>> {
    let t = match prepare_together(vault, vault_dir, secrets, paths, message, now, today)? {
        Ok(t) => t,
        Err(rows) => return Ok(rows),
    };
    Ok(match sender(&t.account, &t.email) {
        Ok(d) => record_together(vault, &t, &d, now, today),
        Err(e) => not_sent_together(vault, &t, &e),
    })
}

/// One invoice of "one email each": its email from the template, then the single-send steps.
pub fn prepare_each(
    vault: &Vault,
    vault_dir: &Path,
    secrets: &dyn Secrets,
    path: &str,
    now: &str,
    today: NaiveDate,
) -> Result<Prepared> {
    let (inv, text) = load(vault, path)?;
    let e = invoice::compose(vault, secrets, &inv, today)?;
    let number = invoices::preview(vault, &inv, today)?.number;
    let message = EmailMessage {
        to: e.to,
        cc: e.cc,
        bcc: e.bcc,
        subject: e.subject,
        body: e.body,
    };
    send::prepare(
        vault,
        vault_dir,
        secrets,
        path,
        &revision(&text),
        None,
        number.as_deref(),
        &message,
        now,
        today,
    )
}

/// "One email each", in the order of their periods. One that can't go says why in its row and
/// the others still go.
pub fn send_each(
    vault: &Vault,
    vault_dir: &Path,
    secrets: &dyn Secrets,
    paths: &[String],
    sender: Sender,
    now: &str,
    today: NaiveDate,
) -> Result<Vec<SentOne>> {
    let mut out = Vec::new();
    for (path, _) in ordered(vault, paths)? {
        let failed = |problem: String| SentOne {
            path: path.clone(),
            number: number_of(vault, &path),
            problem: Some(problem),
            note: None,
        };
        let ready = match prepare_each(vault, vault_dir, secrets, &path, now, today) {
            Ok(Prepared::Go(r)) => r,
            Ok(Prepared::Stop(stop)) => {
                out.push(row(&path, &stop));
                continue;
            }
            Err(e) => {
                out.push(failed(e.to_string()));
                continue;
            }
        };
        let r = match sender(&ready.account, &ready.email) {
            Ok(d) => send::record(vault, &ready, &d.id, now, today)
                .map(|r| send::with_copy(r, d.copy_problem))
                .map_err(|e| {
                    format!(
                        "The email went, but it couldn't be marked sent: {e}. Use I sent it myself."
                    )
                }),
            Err(e) => send::not_sent(
                vault,
                &ready.path,
                today,
                format!("It has its number and its PDF is saved, but the email didn't go: {e}"),
            )
            .map_err(|e| e.to_string()),
        };
        out.push(match r {
            Ok(r) => row(&ready.path, &r),
            Err(problem) => SentOne {
                path: ready.path.clone(),
                number: number_of(vault, &ready.path),
                problem: Some(problem),
                note: None,
            },
        });
    }
    Ok(out)
}

/// How a single send ended, as a batch row.
pub fn row(path: &str, r: &IssueResult) -> SentOne {
    match r {
        IssueResult::Issued { file } => SentOne {
            path: file.path.clone(),
            number: file.invoice.number.clone(),
            problem: None,
            note: None,
        },
        IssueResult::SentNoCopy { file, message } => SentOne {
            path: file.path.clone(),
            number: file.invoice.number.clone(),
            problem: None,
            note: Some(message.clone()),
        },
        IssueResult::NotSent { file, message } => SentOne {
            path: file.path.clone(),
            number: file.invoice.number.clone(),
            problem: Some(message.clone()),
            note: None,
        },
        other => SentOne {
            path: path.to_owned(),
            number: None,
            problem: Some(why(other)),
            note: None,
        },
    }
}

#[cfg(test)]
mod tests;
