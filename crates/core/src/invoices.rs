//! Invoices on disk: drafts in `drafts/`, issued ones in `invoices/<company>/<year>/`.
//! Draft → issue (number, snapshot, file moved) → mark as sent (locked). Format:
//! docs/vault-format/invoice.md; what an invoice shows: [`compute`]; numbers: `crate::numbering`.

pub mod bank;
pub mod compute;
pub mod corrections;
pub mod import;
pub mod payments;

use chrono::NaiveDate;
use serde::Serialize;

use crate::model::{
    Block, Client, HistoryEntry, Identity, Invoice, Line, Period, ServiceList, Snapshot, TaxFile,
    VaultSettings,
};
use crate::numbering::{self, FirstNumber, Issued, Need};
use crate::records::{revision, revision_of};
use crate::vault::{Result, Vault, VaultError, VaultPath};
pub use compute::Computed;

/// One row of the invoice list.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct InvoiceCard {
    /// Vault-relative path; the invoice's id in the app.
    pub path: String,
    pub number: Option<String>,
    pub status: String,
    pub client_name: String,
    /// `credit_note` for a credit note, and the invoice it corrects.
    pub kind: Option<String>,
    pub credits: Option<String>,
    /// The client's file name and the billing company's, as the invoice names them.
    pub client: Option<String>,
    pub identity: Option<String>,
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    /// The service period's first and last day, if it has one: tells drafts apart.
    pub period_start: Option<String>,
    pub period_end: Option<String>,
    #[specta(type = f64)]
    pub total: i64,
    pub currency: Option<String>,
    /// Still owed on a sent invoice; 0 on a draft or one not sent.
    #[specta(type = f64)]
    pub owed: i64,
    /// Not fully paid and past its due date.
    pub overdue: bool,
    /// Why the file can't be used, if it can't.
    pub problem: Option<String>,
}

/// An invoice and what it shows.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct InvoiceFile {
    pub path: String,
    pub invoice: Invoice,
    pub computed: Computed,
    pub revision: String,
    /// Still owed, once sent (F012).
    #[specta(type = f64)]
    pub owed: i64,
    /// Not fully paid and past its due date.
    pub overdue: bool,
    /// What its sent credit notes take off.
    #[specta(type = f64)]
    pub credited: i64,
    /// The currency money arrives in when it's paid, if that isn't the invoice's own: its
    /// company's VAT limit currency (F043). A payment then asks what arrived.
    pub received_in: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InvoiceSave {
    Saved {
        file: Box<InvoiceFile>,
    },
    /// The file changed since it was opened (another window, sync, an editor).
    ChangedOnDisk,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IssueResult {
    Issued {
        file: Box<InvoiceFile>,
    },
    /// Something to ask or fix first; nothing was written.
    Needs {
        need: Need,
    },
    /// The draft can't be issued as it is (no client, no lines…).
    Problem {
        message: String,
    },
    /// Sent and recorded, but its copy in the account's Sent folder didn't save (MAIL-18):
    /// `message` says why.
    SentNoCopy {
        file: Box<InvoiceFile>,
        message: String,
    },
    /// Numbered, but not marked sent: its PDF couldn't be saved. `file` is where it is now, so
    /// Send can be pressed again (decision 0024).
    NotSent {
        file: Box<InvoiceFile>,
        message: String,
    },
    /// Numbered with its PDF saved at `pdf`, for the user to email themselves; not sent yet.
    /// `mailto` opens their mail app with To, Cc, Subject and the message.
    Prepared {
        file: Box<InvoiceFile>,
        pdf: String,
        mailto: String,
    },
    ChangedOnDisk,
}

/// Serializes number-giving within the app, so two issues can't take the same number.
static ISSUING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The records an invoice draws on, read once.
pub struct Loaded {
    pub settings: VaultSettings,
    pub identity: Option<(String, Identity)>,
    pub client: Option<(String, Client)>,
    pub tax: TaxFile,
    pub services: ServiceList,
    pub blocks: Vec<(String, Block)>,
}

/// `r` as it is when `strict`, else a record that can't be read counts as missing.
fn soft<T>(strict: bool, r: Result<Option<T>>) -> Result<Option<T>> {
    if strict { r } else { Ok(r.ok().flatten()) }
}

impl Loaded {
    /// The records `inv` is worked out from. A numbered invoice shows its snapshot, so a record
    /// that can't be read is left out for it instead of stopping it from opening.
    pub fn read(vault: &Vault, inv: &Invoice) -> Result<Self> {
        let strict = inv.is_draft();
        let settings = vault
            .load::<VaultSettings>(&VaultSettings::path())?
            .unwrap_or_default();
        let client = match inv.client.as_deref() {
            Some(slug) => soft(
                strict,
                Client::path(slug).and_then(|p| vault.load::<Client>(&p)),
            )?
            .map(|c| (slug.to_owned(), c)),
            None => None,
        };
        let identity_slug = inv
            .identity
            .clone()
            .or_else(|| client.as_ref().and_then(|(_, c)| c.identity.clone()))
            .or_else(|| settings.default_identity.clone());
        let identity = match identity_slug {
            Some(slug) => soft(
                strict,
                Identity::path(&slug).and_then(|p| vault.load::<Identity>(&p)),
            )?
            .map(|i| (slug, i)),
            None => None,
        };
        let mut blocks = Vec::new();
        if inv.is_draft() {
            for card in crate::blocks::list(vault)? {
                if let Some(b) = card.block {
                    blocks.push((card.slug, b));
                }
            }
        }
        Ok(Self {
            tax: soft(strict, vault.load::<TaxFile>(&TaxFile::path()))?.unwrap_or_default(),
            services: soft(strict, vault.load::<ServiceList>(&ServiceList::path()))?
                .unwrap_or_default(),
            settings,
            identity,
            client,
            blocks,
        })
    }

    pub fn compute(&self, inv: &Invoice, today: NaiveDate) -> Computed {
        let groups = self.settings.country_groups.clone();
        compute::compute(
            inv,
            &compute::Records {
                settings: &self.settings,
                identity: self.identity.as_ref().map(|(s, i)| (s.as_str(), i)),
                client: self.client.as_ref().map(|(s, c)| (s.as_str(), c)),
                tax: &self.tax,
                services: &self.services,
                blocks: &self.blocks,
                groups: &groups,
            },
            today,
        )
    }
}

/// An invoice file's path, or a quote's (#7): what opening, saving and sending take.
pub(crate) fn parse_doc(path: &str) -> Result<VaultPath> {
    match path.split('/').next() {
        Some(Invoice::QUOTES) if path.ends_with(".toml") => VaultPath::new(path),
        _ => parse_path(path),
    }
}

/// An invoice file's path: payments and corrections take only these, never a quote's.
fn parse_path(path: &str) -> Result<VaultPath> {
    let p = VaultPath::new(path)?;
    let first = p.segments().next().unwrap_or_default();
    if !path.ends_with(".toml") || (first != Invoice::ROOT && first != Invoice::DRAFTS) {
        return Err(VaultError::InvalidPath {
            path: path.to_owned(),
        });
    }
    Ok(p)
}

/// Every invoice file: drafts, then `invoices/<company>/<year>/`.
pub(crate) fn paths(vault: &Vault) -> Result<Vec<VaultPath>> {
    let mut out = crate::records::toml_files(vault, &VaultPath::fixed(Invoice::DRAFTS))?;
    out.extend(crate::records::toml_files(
        vault,
        &VaultPath::fixed(Invoice::ROOT),
    )?);
    Ok(out)
}

/// Every invoice: drafts first, then by issue date, latest first.
pub fn list(vault: &Vault, today: NaiveDate) -> Result<Vec<InvoiceCard>> {
    let mut names: std::collections::HashMap<String, String> = Default::default();
    let mut cards = Vec::new();
    let credit = payments::credits(vault)?;
    let credited = |inv: &Invoice| payments::credited_from(&credit, inv);
    for path in paths(vault)? {
        let card = match vault.load::<Invoice>(&path) {
            Ok(Some(inv)) => {
                let client_name = match (&inv.snapshot, inv.client.as_deref()) {
                    (Some(s), _) if !inv.is_draft() => s.to.name.clone(),
                    (_, Some(slug)) => match names.get(slug) {
                        Some(n) => n.clone(),
                        None => {
                            let n = Client::path(slug)
                                .ok()
                                .and_then(|p| vault.load::<Client>(&p).ok().flatten())
                                .map_or_else(|| slug.to_owned(), |c| c.name);
                            names.insert(slug.to_owned(), n.clone());
                            n
                        }
                    },
                    _ => String::new(),
                };
                // A draft stores only what was typed: its total and currency are worked out.
                let mut problem = None;
                let (total, currency) = if inv.is_draft() {
                    match Loaded::read(vault, &inv) {
                        Ok(loaded) => {
                            let c = loaded.compute(&inv, today);
                            (c.totals.total, c.currency)
                        }
                        Err(e) => {
                            problem = Some(e.to_string());
                            (0, inv.currency.clone())
                        }
                    }
                } else {
                    (
                        inv.totals
                            .as_ref()
                            .map_or_else(|| inv.lines.iter().map(|l| l.amount).sum(), |t| t.total),
                        inv.currency.clone(),
                    )
                };
                InvoiceCard {
                    path: path.to_string(),
                    number: inv.number.clone(),
                    status: inv.state().to_owned(),
                    client_name,
                    kind: inv.kind.clone(),
                    credits: inv.credits.clone(),
                    client: inv.client.clone(),
                    identity: inv.identity.clone(),
                    issue_date: inv.issue_date.clone(),
                    due_date: inv.due_date.clone(),
                    period_start: inv.period.as_ref().map(|p| p.start.clone()),
                    period_end: inv.period.as_ref().map(|p| p.end.clone()),
                    total,
                    currency,
                    owed: payments::owed(&inv, credited(&inv)),
                    overdue: payments::overdue(&inv, credited(&inv), today),
                    problem,
                }
            }
            Ok(None) => continue,
            Err(e) => InvoiceCard {
                path: path.to_string(),
                number: None,
                status: String::new(),
                client_name: String::new(),
                kind: None,
                credits: None,
                client: None,
                identity: None,
                issue_date: None,
                due_date: None,
                period_start: None,
                period_end: None,
                total: 0,
                currency: None,
                owed: 0,
                overdue: false,
                problem: Some(e.to_string()),
            },
        };
        cards.push(card);
    }
    cards.sort_by(|a, b| {
        let draft = |c: &InvoiceCard| c.status != "draft";
        // Drafts first, in the order of their periods (catch-up weeks read in order); then newest.
        (
            draft(a),
            std::cmp::Reverse(&a.issue_date),
            &a.period_start,
            &a.path,
        )
            .cmp(&(
                draft(b),
                std::cmp::Reverse(&b.issue_date),
                &b.period_start,
                &b.path,
            ))
    });
    Ok(cards)
}

/// A new draft for `client` (none: chosen in the editor). Its file name is the day and client.
pub fn new_draft(
    vault: &Vault,
    client: Option<&str>,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceFile> {
    let base = format!("{}-{}", compute::iso(today), client.unwrap_or("invoice"));
    let taken: Vec<String> = crate::records::toml_files(vault, &VaultPath::fixed(Invoice::DRAFTS))?
        .iter()
        .filter_map(|p| {
            p.file_name()
                .map(|n| n.trim_end_matches(".toml").to_owned())
        })
        .collect();
    let id = crate::records::unique(&crate::records::word(&base, '-', "invoice"), &taken, '-');
    let inv = Invoice {
        status: "draft".into(),
        client: client.map(str::to_owned),
        history: vec![event(now, "created", None)],
        ..Default::default()
    };
    let path = Invoice::draft_path(&id)?;
    vault.save(&path, &inv)?;
    load(vault, path.as_str(), today)
}

pub fn load(vault: &Vault, path: &str, today: NaiveDate) -> Result<InvoiceFile> {
    let p = parse_doc(path)?;
    let (inv, text) = vault
        .load_with_text::<Invoice>(&p)?
        .ok_or_else(|| VaultError::NotFound {
            path: path.to_owned(),
        })?;
    let computed = computed(vault, &inv, today)?;
    let credited = payments::credited(vault, &inv)?;
    let received_in = received_in(vault, &inv);
    Ok(InvoiceFile {
        path: p.to_string(),
        owed: payments::owed(&inv, credited),
        overdue: payments::overdue(&inv, credited, today),
        credited,
        received_in,
        invoice: inv,
        computed,
        revision: revision(&text),
    })
}

/// The first VAT limit currency of `inv`'s company that isn't the invoice's own, if any.
fn received_in(vault: &Vault, inv: &Invoice) -> Option<String> {
    let slug = inv.identity.as_deref()?;
    let company = vault.load::<Identity>(&Identity::path(slug).ok()?).ok()??;
    company
        .tax_thresholds
        .iter()
        .filter_map(|t| t.currency.clone())
        .find(|c| Some(c.as_str()) != inv.currency.as_deref())
}

/// What `inv` would show, without saving (the editor calls it as the user types).
pub fn preview(vault: &Vault, inv: &Invoice, today: NaiveDate) -> Result<Computed> {
    computed(vault, inv, today)
}

/// What the editor shows for `inv`, with its number: its own, or for a draft the one it would
/// get if sent on its issue date (none while the series needs an answer first).
fn computed(vault: &Vault, inv: &Invoice, today: NaiveDate) -> Result<Computed> {
    let loaded = Loaded::read(vault, inv)?;
    let mut c = loaded.compute(inv, today);
    c.number = if !inv.is_draft() {
        inv.number.clone()
    } else if inv.is_quote() {
        match (loaded.identity.as_ref(), compute::date(&c.issue_date)) {
            (Some(company), Some(day)) => Some(
                numbering::plan_quote(
                    &loaded.settings,
                    (&company.0, &company.1),
                    loaded.client.as_ref().map(|(s, c)| (s.as_str(), c)),
                    day,
                    &crate::quotes::numbered(vault).unwrap_or_default(),
                )
                .number,
            ),
            _ => None,
        }
    } else if let (Some(client), Some(company), Some(day), Ok(numbered)) = (
        loaded.client.as_ref(),
        loaded.identity.as_ref(),
        compute::date(&c.issue_date),
        // An unreadable numbered file stops sending, not the preview of the coming number.
        issued(vault),
    ) {
        numbering::plan(
            &loaded.settings,
            (&company.0, &company.1),
            Some((&client.0, &client.1)),
            day,
            &numbered,
            None,
        )
        .ok()
        .map(|p| p.number)
    } else {
        None
    };
    Ok(c)
}

fn locked(path: &str) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message:
            "This invoice was sent, so it can't be changed. Corrections come with credit notes."
                .into(),
    }
}

/// Saves what was typed. A draft keeps only that; an issued invoice keeps its number, dates of
/// issue, parties and series, and its amounts and tax are worked out again. A sent one refuses.
pub fn save(
    vault: &Vault,
    path: &str,
    mut inv: Invoice,
    base: &str,
    now: &str,
    today: NaiveDate,
) -> Result<InvoiceSave> {
    let p = parse_doc(path)?;
    let current = vault.load_with_text::<Invoice>(&p)?;
    let text = current.as_ref().map(|(_, t)| t.as_str());
    if revision_of(text) != base {
        return Ok(InvoiceSave::ChangedOnDisk);
    }
    let Some((stored, _)) = current else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    tidy(&mut inv);
    // What a credit note corrects is fixed when it's made.
    inv.kind = stored.kind.clone();
    inv.credits = stored.credits.clone();
    if stored.is_draft() {
        inv.status = "draft".into();
        inv.number = None;
        inv.numbering = None;
        inv.snapshot = None;
        inv.history = stored.history.clone();
        for l in &mut inv.lines {
            if let (Some(q), Some(r)) = (l.quantity, l.rate) {
                l.amount = compute::line_amount(q, r);
            }
        }
    } else {
        if stored.state() != "issued" {
            return Err(if stored.is_quote() {
                VaultError::Invalid {
                    path: path.to_owned(),
                    message: "This quote was sent, so it can't be changed.".into(),
                }
            } else {
                locked(path)
            });
        }
        inv.status = "issued".into();
        inv.number = stored.number.clone();
        inv.numbering = stored.numbering.clone();
        inv.issue_date = stored.issue_date.clone();
        inv.identity = stored.identity.clone();
        inv.client = stored.client.clone();
        inv.currency = stored.currency.clone();
        inv.history = stored.history.clone();
        if inv.snapshot.is_none() {
            inv.snapshot = stored.snapshot.clone();
        }
        let loaded = Loaded::read(vault, &inv)?;
        let c = loaded.compute(&inv, today);
        inv.lines = c.lines;
        inv.tax_summary = c.tax_summary;
        inv.totals = Some(c.totals);
        if inv != stored {
            inv.history.push(event(now, "edited", None));
        }
    }
    vault.save(&p, &inv)?;
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}

/// Moves a draft to the trash. Issued invoices are never deleted (they are cancelled, F012).
pub fn delete_draft(vault: &Vault, path: &str) -> Result<()> {
    let p = parse_doc(path)?;
    let inv = vault
        .load::<Invoice>(&p)?
        .ok_or_else(|| VaultError::NotFound {
            path: path.to_owned(),
        })?;
    if inv.is_quote() && !inv.is_draft() {
        return Err(VaultError::Invalid {
            path: path.to_owned(),
            message: "A sent quote stays, with its number. Mark it declined instead.".into(),
        });
    }
    let folder = if inv.is_quote() {
        Invoice::QUOTES
    } else {
        Invoice::DRAFTS
    };
    if !inv.is_draft() || !path.starts_with(folder) {
        return Err(VaultError::Invalid {
            path: path.to_owned(),
            message:
                "Only drafts can be deleted. An issued invoice keeps its number; cancel it instead."
                    .into(),
        });
    }
    vault.delete(&p)
}

/// Every numbered invoice in the vault.
fn issued(vault: &Vault) -> Result<Vec<Issued>> {
    let mut out = Vec::new();
    for path in paths(vault)? {
        if path.as_str().starts_with(Invoice::DRAFTS) {
            continue;
        }
        let company = path.segments().nth(1).unwrap_or_default().to_owned();
        // A file that can't be read can't be numbered past: stop rather than risk a duplicate.
        let Some(inv) = vault.load::<Invoice>(&path)? else {
            continue;
        };
        if let Some(number) = inv.number {
            out.push(Issued {
                identity: inv.identity.unwrap_or(company),
                number,
                numbering: inv.numbering,
                issue_date: inv.issue_date.as_deref().and_then(compute::date),
            });
        }
    }
    Ok(out)
}

/// Gives the draft its number, writes what it prints, and moves it to its year's folder.
pub fn issue(
    vault: &Vault,
    path: &str,
    base: &str,
    first: Option<&FirstNumber>,
    now: &str,
    today: NaiveDate,
) -> Result<IssueResult> {
    let _guard = ISSUING.lock().unwrap_or_else(|e| e.into_inner());
    let p = parse_doc(path)?;
    let Some((draft, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if revision(&text) != base {
        return Ok(IssueResult::ChangedOnDisk);
    }
    let problem = |m: &str| {
        Ok(IssueResult::Problem {
            message: m.to_owned(),
        })
    };
    if !draft.is_draft() {
        return problem("This invoice has its number already.");
    }
    let loaded = Loaded::read(vault, &draft)?;
    let Some((client_slug, client)) = &loaded.client else {
        return problem("Choose who the invoice is for.");
    };
    let Some((company_slug, company)) = &loaded.identity else {
        return problem("Choose the company that bills this invoice.");
    };
    if draft.lines.is_empty() {
        return problem("Add a line first.");
    }
    let c = loaded.compute(&draft, today);
    if c.currency.is_none() {
        return problem("Choose the invoice's currency.");
    }
    let Some(issue_date) = compute::date(&c.issue_date) else {
        return problem("The issue date isn't a date.");
    };
    if draft.is_quote() {
        // A quote has its own series and stays in its file (#7).
        let planned = numbering::plan_quote(
            &loaded.settings,
            (company_slug, company),
            Some((client_slug, client)),
            issue_date,
            &crate::quotes::numbered(vault)?,
        );
        let mut inv = stamp(&draft, &loaded, &c, planned, now);
        inv.valid_until = c.due_date.clone();
        inv.due_date = None;
        vault.save(&p, &inv)?;
        return Ok(IssueResult::Issued {
            file: Box::new(load(vault, p.as_str(), today)?),
        });
    }
    let planned = match numbering::plan(
        &loaded.settings,
        (company_slug, company),
        Some((client_slug, client)),
        issue_date,
        &issued(vault)?,
        first,
    ) {
        Ok(p) => p,
        Err(need) => return Ok(IssueResult::Needs { need }),
    };
    let target = Invoice::issued_path(company_slug, planned.numbering.year, &planned.number)?;
    if vault.store().exists(&target) {
        return Ok(IssueResult::Needs {
            need: Need::Taken {
                number: planned.number,
            },
        });
    }
    let inv = stamp(&draft, &loaded, &c, planned, now);
    vault.save(&target, &inv)?;
    // Written before the draft goes: a failure here leaves both, never neither.
    vault.delete(&p)?;
    Ok(IssueResult::Issued {
        file: Box::new(load(vault, target.as_str(), today)?),
    })
}

/// `draft` with its number and everything it prints written into it: issued.
fn stamp(
    draft: &Invoice,
    loaded: &Loaded,
    c: &Computed,
    planned: numbering::Planned,
    now: &str,
) -> Invoice {
    let mut inv = draft.clone();
    inv.status = "issued".into();
    inv.number = Some(planned.number.clone());
    inv.numbering = Some(planned.numbering);
    inv.identity = loaded.identity.as_ref().map(|(s, _)| s.clone());
    inv.client = loaded.client.as_ref().map(|(s, _)| s.clone());
    inv.currency = c.currency.clone();
    inv.issue_date = Some(c.issue_date.clone());
    inv.supply_date = Some(c.supply_date.clone());
    inv.due_date = c.due_date.clone();
    let style = crate::pdf::invoice::style(draft, loaded);
    inv.snapshot = Some(Snapshot {
        from: c.from.clone(),
        to: c.to.clone(),
        paper: Some(c.paper.clone()),
        language: Some(style.language.clone()),
        date_format: Some(style.date_format.clone()),
        number_format: Some(style.number_example()),
        ..Default::default()
    });
    // How it prints is fixed with it, so a later client or vault change doesn't alter its PDF.
    inv.template = Some(crate::pdf::invoice::template_name(draft, loaded));
    inv.mode = Some(crate::pdf::invoice::mode(draft, loaded));
    inv.lines = c.lines.clone();
    inv.blocks = c.blocks.clone();
    inv.tax_summary = c.tax_summary.clone();
    inv.totals = Some(c.totals.clone());
    inv.history.push(event(now, "issued", Some(planned.number)));
    inv
}

/// Sends an invoice (decision 0023): a draft gets its number (asking where a new series starts),
/// and the invoice is marked sent, which locks it. A numbered invoice not sent yet keeps its number.
/// Gives a draft its number for sending (a numbered one stays as it is): its path and revision
/// now, or what stops it (a question, a problem, a change on disk). If sending then fails, it is
/// a valid "not sent" invoice.
pub fn numbered_for_send(
    vault: &Vault,
    path: &str,
    base: &str,
    first: Option<&FirstNumber>,
    now: &str,
    today: NaiveDate,
) -> Result<std::result::Result<(String, String), IssueResult>> {
    let p = parse_doc(path)?;
    let Some((inv, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if let Some(message) = credit_note_problem(vault, &inv, today)? {
        return Ok(Err(IssueResult::Problem { message }));
    }
    if !inv.is_draft() {
        // Sent stays sent: no second email, no new PDF over the one that went.
        if inv.state() != "issued" {
            return Ok(Err(IssueResult::Problem {
                message: "This invoice is marked as sent already.".into(),
            }));
        }
        if revision(&text) != base {
            return Ok(Err(IssueResult::ChangedOnDisk));
        }
        return Ok(Ok((path.to_owned(), base.to_owned())));
    }
    Ok(match issue(vault, path, base, first, now, today)? {
        IssueResult::Issued { file } => Ok((file.path, file.revision)),
        other => Err(other),
    })
}

/// What stops a credit note being sent: the invoice it corrects must be sent and still open to
/// correction, for the same company, client and currency, and it can't take off more than is left.
fn credit_note_problem(vault: &Vault, note: &Invoice, today: NaiveDate) -> Result<Option<String>> {
    if !note.is_credit_note() {
        return Ok(None);
    }
    let Some(number) = note.credits.clone() else {
        return Ok(Some(
            "This credit note doesn't say which invoice it corrects.".into(),
        ));
    };
    let found = match note.identity.clone() {
        Some(identity) => payments::find(vault, &(identity, number.clone()))?,
        None => None,
    };
    let Some((_, inv)) = found else {
        return Ok(Some(format!(
            "Invoice {number} isn't among this company's invoices: a credit note goes with the company and invoice it corrects."
        )));
    };
    if !matches!(inv.state(), "sent" | "partially_paid" | "paid") {
        return Ok(Some(format!(
            "Invoice {number} isn't sent now, so there's nothing for this credit note to correct."
        )));
    }
    if note.client != inv.client || note.currency != inv.currency {
        return Ok(Some(format!(
            "A credit note has the client and currency of invoice {number}."
        )));
    }
    let amount = if note.is_draft() {
        computed(vault, note, today)?.totals.total
    } else {
        payments::total(note)
    };
    let left = payments::total(&inv) - payments::credited(vault, &inv)?;
    if amount > left {
        let currency = inv.currency.clone().unwrap_or_default();
        return Ok(Some(format!(
            "That's more than is left to correct on {number}: {} {currency}.",
            crate::pdf::data::money(left.max(0), &currency)
        )));
    }
    Ok(None)
}

pub fn send(
    vault: &Vault,
    path: &str,
    base: &str,
    first: Option<&FirstNumber>,
    now: &str,
    today: NaiveDate,
    save_pdf: &dyn Fn(&Invoice) -> Result<Option<String>>,
) -> Result<IssueResult> {
    let (path, base) = match numbered_for_send(vault, path, base, first, now, today)? {
        Ok(at) => at,
        Err(stop) => return Ok(stop),
    };
    // The PDF is saved before the invoice is marked sent: if it can't be, the invoice keeps its
    // number, isn't sent, and the editor gets where it is now to send again (decision 0024).
    let numbered = vault
        .load::<Invoice>(&parse_doc(&path)?)?
        .ok_or_else(|| VaultError::NotFound { path: path.clone() })?;
    let pdf = match save_pdf(&numbered) {
        Ok(pdf) => pdf,
        Err(e) => {
            return Ok(IssueResult::NotSent {
                file: Box::new(load(vault, &path, today)?),
                message: format!(
                    "It has its number, but its PDF couldn't be saved, so it isn't marked sent: {e}"
                ),
            });
        }
    };
    Ok(match mark_sent(vault, &path, &base, now, today, pdf)? {
        InvoiceSave::Saved { file } => IssueResult::Issued { file },
        InvoiceSave::ChangedOnDisk => IssueResult::ChangedOnDisk,
    })
}

/// Locks an issued invoice: from now on it changes only through payments and credit notes.
/// `pdf` is where its PDF was saved, recorded in its history.
pub fn mark_sent(
    vault: &Vault,
    path: &str,
    base: &str,
    now: &str,
    today: NaiveDate,
    pdf: Option<String>,
) -> Result<InvoiceSave> {
    mark_sent_with(vault, path, base, now, today, pdf, None)
}

/// Adds a history entry to a numbered invoice (no revision check: just after it was numbered).
pub fn note(
    vault: &Vault,
    path: &str,
    now: &str,
    what: &str,
    detail: Option<String>,
) -> Result<()> {
    let p = parse_doc(path)?;
    let Some(mut inv) = vault.load::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    inv.history.push(event(now, what, detail));
    vault.save(&p, &inv).map(|_| ())
}

/// [`mark_sent`], noting who it was emailed to (`emailed`) after the PDF.
pub fn mark_sent_with(
    vault: &Vault,
    path: &str,
    base: &str,
    now: &str,
    today: NaiveDate,
    pdf: Option<String>,
    emailed: Option<String>,
) -> Result<InvoiceSave> {
    let p = parse_doc(path)?;
    let Some((mut inv, text)) = vault.load_with_text::<Invoice>(&p)? else {
        return Err(VaultError::NotFound {
            path: path.to_owned(),
        });
    };
    if revision(&text) != base {
        return Ok(InvoiceSave::ChangedOnDisk);
    }
    if inv.state() != "issued" {
        return Err(VaultError::Invalid {
            path: path.to_owned(),
            message: if inv.is_draft() {
                "This draft has no number yet: send it to give it one.".into()
            } else {
                "This invoice is marked as sent already.".into()
            },
        });
    }
    inv.status = "sent".into();
    if let Some(file) = pdf {
        inv.history.push(event(now, "pdf_saved", Some(file)));
    }
    if let Some(detail) = emailed {
        inv.history.push(event(now, "emailed", Some(detail)));
    }
    inv.history.push(event(now, "sent", None));
    vault.save(&p, &inv)?;
    if inv.is_credit_note() {
        payments::recheck(vault, &inv, now)?;
    }
    Ok(InvoiceSave::Saved {
        file: Box::new(load(vault, path, today)?),
    })
}

/// A line from a service for `client`: its text with the period's dates, the client's price, its tax.
pub fn line_from_service(
    vault: &Vault,
    service: &str,
    client: Option<&str>,
    period: Option<Period>,
    currency: Option<&str>,
) -> Result<Line> {
    let d = crate::services::line_defaults(vault, service, client)?;
    let description = period_text(vault, client, period.as_ref(), &d.description)?;
    // A price in another currency than the invoice's is left for the user to type.
    let rate = d.rate.filter(|_| match (currency, d.currency.as_deref()) {
        (Some(want), Some(have)) => want == have,
        _ => true,
    });
    let quantity = rate.map(|_| 1.0);
    Ok(Line {
        description,
        quantity,
        unit: d.unit.filter(|u| u != "fixed"),
        rate,
        amount: rate.unwrap_or(0),
        // The tax stays automatic: the service's code comes through the chain from `service`,
        // below a code chosen for the whole invoice (decisions 0020, 0026).
        period,
        service: Some(service.to_owned()),
        ..Default::default()
    })
}

/// `text` with its placeholders filled for `client` and `period`: a line's description.
pub(crate) fn period_text(
    vault: &Vault,
    client: Option<&str>,
    period: Option<&Period>,
    text: &str,
) -> Result<String> {
    let settings = vault
        .load::<VaultSettings>(&VaultSettings::path())?
        .unwrap_or_default();
    let client_file = match client {
        Some(slug) => vault.load::<Client>(&Client::path(slug)?)?,
        None => None,
    };
    let dates = period.and_then(|p| Some((compute::date(&p.start)?, compute::date(&p.end)?)));
    Ok(crate::placeholders::Facts {
        settings: &settings,
        identity: None,
        client: client.zip(client_file.as_ref()),
        invoice: None,
        period: dates,
        vault_dir: None,
    }
    .context(crate::placeholders::Use::Text)
    .render(text)
    .text)
}

fn tidy(inv: &mut Invoice) {
    let clean = |s: &mut Option<String>| {
        if s.as_deref().is_some_and(|v| v.trim().is_empty()) {
            *s = None;
        }
    };
    clean(&mut inv.notes);
    clean(&mut inv.supply_date);
    clean(&mut inv.due_date);
    clean(&mut inv.currency);
    clean(&mut inv.identity);
    clean(&mut inv.client);
    for l in &mut inv.lines {
        l.description = l.description.trim().to_owned();
        if l.tax.as_ref().is_some_and(|t| t.code.trim().is_empty()) {
            l.tax = None;
        }
    }
    inv.blocks
        .retain(|b| !b.slug.is_empty() || b.text.as_deref().is_some_and(|t| !t.trim().is_empty()));
}

pub(crate) fn event(now: &str, what: &str, detail: Option<String>) -> HistoryEntry {
    HistoryEntry {
        at: now.to_owned(),
        event: what.to_owned(),
        detail,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests;
