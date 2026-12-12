//! Schedules (F013): an invoice made for each period (catch-up, a range, or the next one now), or a
//! template made on demand. Generating writes drafts through `crate::invoices`, so they follow the
//! same rules as one made by hand; nothing is sent here. Format: docs/vault-format/schedule.md.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde::Serialize;

use crate::invoices::{self, InvoiceSave, compute};
use crate::model::{Client, Invoice, Line, Period, Schedule, ScheduleQuantity, ServiceList};
use crate::periods::{self, Span};
use crate::records::revision;
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// A period as the app shows it: the days it covers, and the days it prints (Monday to Friday).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct PeriodView {
    pub start: String,
    pub end: String,
    pub shown_start: String,
    pub shown_end: String,
}

/// One row of the schedules list.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ScheduleCard {
    pub slug: String,
    pub name: String,
    pub client: String,
    pub client_name: String,
    pub cadence: String,
    pub active: bool,
    pub last_billed_until: Option<String>,
    /// Periods over (or under way, when the schedule counts it) and not billed yet.
    pub to_bill: Vec<PeriodView>,
    /// The next period, over or not: what "Make the next one now" makes.
    pub next: Option<PeriodView>,
    /// Why the file can't be used, if it can't.
    pub problem: Option<String>,
    /// The lines whose quantity is asked per period, by what they say (SCHED-12).
    pub asks: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ScheduleFile {
    pub slug: String,
    pub schedule: Schedule,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ScheduleSave {
    Saved { file: Box<ScheduleFile> },
    ChangedOnDisk,
}

/// The cadences `crate::periods` knows, plus `none` (made on demand).
pub const CADENCES: [&str; 6] = [
    "weekly",
    "biweekly",
    "monthly",
    "quarterly",
    "yearly",
    "none",
];

fn invalid(path: &str, message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message: message.into(),
    }
}

/// How the schedule's periods read: a week can show Monday to Friday; other cadences always
/// show their whole period (a month trimmed to weekdays would misstate the supply).
fn display(s: &Schedule) -> Option<&str> {
    match s.cadence.as_str() {
        "weekly" | "biweekly" => s.period_display.as_deref(),
        _ => None,
    }
}

fn view(p: Span, display: Option<&str>) -> PeriodView {
    let s = periods::shown(p, display);
    PeriodView {
        start: compute::iso(p.start),
        end: compute::iso(p.end),
        shown_start: compute::iso(s.start),
        shown_end: compute::iso(s.end),
    }
}

fn first_day(s: &Schedule, path: &str) -> Result<NaiveDate> {
    compute::date(&s.starts_on).ok_or_else(|| {
        invalid(
            path,
            format!("\"{}\" isn't a first day like 2026-01-05.", s.starts_on),
        )
    })
}

/// The schedule's name as shown: its own, else the client's and the cadence.
fn name_of(s: &Schedule, client_name: &str) -> String {
    s.name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| {
            let how = match s.cadence.as_str() {
                "weekly" => "weekly",
                "biweekly" => "every two weeks",
                "monthly" => "monthly",
                "quarterly" => "quarterly",
                "yearly" => "yearly",
                _ => "when I make it",
            };
            format!("{client_name}, {how}")
        })
}

fn slugs(vault: &Vault) -> Result<Vec<String>> {
    Ok(
        crate::records::toml_files(vault, &VaultPath::fixed(Schedule::ROOT))?
            .iter()
            .filter_map(|p| {
                p.file_name()
                    .map(|n| n.trim_end_matches(".toml").to_owned())
            })
            .collect(),
    )
}

/// Every schedule with what it has to bill on `today`.
pub fn list(vault: &Vault, today: NaiveDate) -> Result<Vec<ScheduleCard>> {
    let mut out = Vec::new();
    for slug in slugs(vault)? {
        let path = Schedule::path(&slug)?;
        let card = match vault.load::<Schedule>(&path) {
            Ok(Some(s)) => {
                let client_name = Client::path(&s.client)
                    .ok()
                    .and_then(|p| vault.load::<Client>(&p).ok().flatten())
                    .map_or_else(|| s.client.clone(), |c| c.name);
                let display = display(&s);
                let billed = s.last_billed_until.as_deref().and_then(compute::date);
                let (to_bill, next, problem) = if s.cadence == "none" {
                    (vec![], None, None)
                } else {
                    match first_day(&s, path.as_str()) {
                        Ok(first) => (
                            if s.active {
                                periods::to_bill(
                                    &s.cadence,
                                    first,
                                    billed,
                                    today,
                                    s.include_current_period,
                                )
                                .into_iter()
                                .map(|p| view(p, display))
                                .collect()
                            } else {
                                vec![]
                            },
                            periods::next(&s.cadence, first, billed).map(|p| view(p, display)),
                            None,
                        ),
                        Err(e) => (vec![], None, Some(e.to_string())),
                    }
                };
                ScheduleCard {
                    slug: slug.clone(),
                    name: name_of(&s, &client_name),
                    client: s.client.clone(),
                    client_name,
                    cadence: s.cadence.clone(),
                    active: s.active,
                    last_billed_until: s.last_billed_until.clone(),
                    to_bill,
                    next,
                    problem,
                    asks: asks(vault, &s),
                }
            }
            Ok(None) => continue,
            Err(e) => ScheduleCard {
                slug: slug.clone(),
                name: slug.clone(),
                client: String::new(),
                client_name: String::new(),
                cadence: String::new(),
                active: false,
                last_billed_until: None,
                to_bill: vec![],
                next: None,
                problem: Some(e.to_string()),
                asks: vec![],
            },
        };
        out.push(card);
    }
    out.sort_by(|a, b| {
        (a.client_name.to_lowercase(), &a.name).cmp(&(b.client_name.to_lowercase(), &b.name))
    });
    Ok(out)
}

/// What each line with `quantity = "ask"` says: its own text, else its service's name.
fn asks(vault: &Vault, s: &Schedule) -> Vec<String> {
    let services = vault
        .load::<ServiceList>(&ServiceList::path())
        .ok()
        .flatten()
        .unwrap_or_default()
        .services;
    s.lines
        .iter()
        .filter(|l| matches!(l.quantity, Some(ScheduleQuantity::Word(_))))
        .map(|l| {
            l.description.clone().unwrap_or_else(|| {
                let slug = l.service.clone().unwrap_or_default();
                services
                    .iter()
                    .find(|x| x.slug == slug)
                    .map_or(slug, |x| x.name.clone())
            })
        })
        .collect()
}

/// The periods of a schedule starting within `from..=to` (a range to bill by hand).
pub fn between(vault: &Vault, slug: &str, from: &str, to: &str) -> Result<Vec<PeriodView>> {
    let path = Schedule::path(slug)?;
    let s = vault
        .load::<Schedule>(&path)?
        .ok_or_else(|| VaultError::NotFound {
            path: path.to_string(),
        })?;
    let first = first_day(&s, path.as_str())?;
    let (Some(from), Some(to)) = (compute::date(from), compute::date(to)) else {
        return Err(invalid(path.as_str(), "Choose both days of the range."));
    };
    Ok(periods::starting_between(&s.cadence, first, from, to)
        .into_iter()
        .map(|p| view(p, display(&s)))
        .collect())
}

pub fn load(vault: &Vault, slug: &str) -> Result<ScheduleFile> {
    let path = Schedule::path(slug)?;
    let (schedule, text) =
        vault
            .load_with_text::<Schedule>(&path)?
            .ok_or_else(|| VaultError::NotFound {
                path: path.to_string(),
            })?;
    Ok(ScheduleFile {
        slug: slug.to_owned(),
        schedule,
        revision: revision(&text),
    })
}

/// Saves `schedule` as `slug` (a new one when `base` is empty).
pub fn save(vault: &Vault, slug: &str, schedule: Schedule, base: &str) -> Result<ScheduleSave> {
    let path = Schedule::path(slug)?;
    let p = path.as_str().to_owned();
    if schedule.client.trim().is_empty() {
        return Err(invalid(&p, "Choose the client."));
    }
    if !CADENCES.contains(&schedule.cadence.as_str()) {
        return Err(invalid(
            &p,
            format!("\"{}\" isn't a cadence the app knows.", schedule.cadence),
        ));
    }
    if schedule.cadence != "none" {
        first_day(&schedule, &p)?;
    }
    match vault.load_with_text::<Schedule>(&path)? {
        Some((_, text)) if revision(&text) != base => return Ok(ScheduleSave::ChangedOnDisk),
        None if !base.is_empty() => return Ok(ScheduleSave::ChangedOnDisk),
        _ => {}
    }
    vault.save(&path, &schedule)?;
    Ok(ScheduleSave::Saved {
        file: Box::new(load(vault, slug)?),
    })
}

/// Saves a new schedule under a file name made from its client and cadence.
pub fn create(vault: &Vault, schedule: Schedule) -> Result<ScheduleSave> {
    let taken = slugs(vault)?;
    let slug =
        crate::clients::slug_for(&format!("{} {}", schedule.client, schedule.cadence), &taken);
    save(vault, &slug, schedule, "")
}

/// Moves the schedule to the vault's trash; the invoices it made stay.
pub fn delete(vault: &Vault, slug: &str) -> Result<()> {
    vault.delete(&Schedule::path(slug)?)
}

/// The lines for one period (or none, for a template without periods).
fn lines_for(
    vault: &Vault,
    s: &Schedule,
    currency: Option<&str>,
    period: Option<&Period>,
    asked: &[Option<f64>],
) -> Result<Vec<Line>> {
    let mut asked = asked.iter().copied();
    let mut out = Vec::new();
    for l in &s.lines {
        let mut line = match &l.service {
            Some(svc) => {
                invoices::line_from_service(vault, svc, Some(&s.client), period.cloned(), currency)?
            }
            None => Line::default(),
        };
        if let Some(d) = &l.description {
            line.description = invoices::period_text(vault, Some(&s.client), period, d)?;
        }
        if l.unit.is_some() {
            line.unit = l.unit.clone();
        }
        if l.rate.is_some() {
            line.rate = l.rate;
        }
        match l.quantity {
            Some(ScheduleQuantity::Number(q)) => line.quantity = Some(q),
            // Entered for this period, else left empty for the draft (SCHED-12).
            Some(ScheduleQuantity::Word(_)) => {
                line.quantity = asked.next().flatten();
                line.amount = 0;
            }
            None => {}
        }
        let ask = matches!(l.quantity, Some(ScheduleQuantity::Word(_)));
        if let Some(rate) = line.rate {
            let q = if ask {
                line.quantity
            } else {
                Some(*line.quantity.get_or_insert(1.0))
            };
            if let Some(q) = q {
                line.amount = compute::line_amount(q, rate);
            }
        }
        line.period = period.cloned();
        out.push(line);
    }
    Ok(out)
}

/// Makes the drafts for the periods starting on `starts` (one each, or one with a line per period
/// when the schedule combines them), and moves `last_billed_until` on. Returns their paths.
pub fn generate(
    vault: &Vault,
    slug: &str,
    starts: &[String],
    quantities: &HashMap<String, Vec<Option<f64>>>,
    now: &str,
    today: NaiveDate,
) -> Result<Vec<String>> {
    // The quantities entered for the period starting on `start` ("" without periods).
    let asked = |start: &str| quantities.get(start).map(Vec::as_slice).unwrap_or(&[]);
    let path = Schedule::path(slug)?;
    let p = path.as_str().to_owned();
    let mut s = vault
        .load::<Schedule>(&path)?
        .ok_or_else(|| VaultError::NotFound { path: p.clone() })?;
    let client = vault
        .load::<Client>(&Client::path(&s.client)?)?
        .ok_or_else(|| {
            invalid(
                &p,
                format!("The client \"{}\" isn't in the vault.", s.client),
            )
        })?;
    let currency = s.currency.clone().or(client.currency.clone());
    let display = display(&s).map(str::to_owned);

    let mut spans: Vec<Span> = Vec::new();
    if s.cadence != "none" {
        let first = first_day(&s, &p)?;
        for start in starts {
            let day = compute::date(start)
                .ok_or_else(|| invalid(&p, format!("\"{start}\" isn't a day.")))?;
            let span = periods::starting_between(&s.cadence, first, day, day)
                .into_iter()
                .next()
                .ok_or_else(|| {
                    invalid(&p, format!("No period of this schedule starts on {start}."))
                })?;
            spans.push(span);
        }
        spans.sort_by_key(|x| x.start);
        spans.dedup();
        if spans.is_empty() {
            return Err(invalid(&p, "Choose at least one period."));
        }
    }
    let period_of = |x: Span| {
        let shown = periods::shown(x, display.as_deref());
        Period {
            start: compute::iso(shown.start),
            end: compute::iso(shown.end),
            ..Default::default()
        }
    };
    // Each invoice: its period (if any) and its lines.
    // Each invoice: its period (if any), its lines, and the last day it bills.
    let mut invoices_to_make: Vec<(Option<Period>, Vec<Line>, Option<NaiveDate>)> = Vec::new();
    if spans.is_empty() {
        invoices_to_make.push((
            None,
            lines_for(vault, &s, currency.as_deref(), None, asked(""))?,
            None,
        ));
    } else if s.combine && spans.len() > 1 {
        let mut lines = Vec::new();
        for x in &spans {
            lines.extend(lines_for(
                vault,
                &s,
                currency.as_deref(),
                Some(&period_of(*x)),
                asked(&compute::iso(x.start)),
            )?);
        }
        let whole = Period {
            start: period_of(spans[0]).start,
            end: period_of(spans[spans.len() - 1]).end,
            ..Default::default()
        };
        invoices_to_make.push((Some(whole), lines, spans.last().map(|x| x.end)));
    } else {
        for x in &spans {
            let per = period_of(*x);
            invoices_to_make.push((
                Some(per.clone()),
                lines_for(
                    vault,
                    &s,
                    currency.as_deref(),
                    Some(&per),
                    asked(&compute::iso(x.start)),
                )?,
                Some(x.end),
            ));
        }
    }

    let mut made = Vec::new();
    for (period, lines, until) in invoices_to_make {
        let draft = invoices::new_draft(vault, Some(&s.client), now, today)?;
        let inv = Invoice {
            schedule: Some(slug.to_owned()),
            identity: s.identity.clone(),
            currency: s.currency.clone(),
            period,
            lines,
            notes: s.notes.clone(),
            add_blocks: s.blocks.clone(),
            exclude_blocks: s.exclude_blocks.clone(),
            ..draft.invoice.clone()
        };
        match invoices::save(vault, &draft.path, inv, &draft.revision, now, today)? {
            InvoiceSave::Saved { file } => made.push(file.path),
            InvoiceSave::ChangedOnDisk => {
                return Err(invalid(&draft.path, "The draft changed while it was made."));
            }
        }
        // Moved on with each draft, so a failure halfway never bills a week twice.
        let billed = s.last_billed_until.as_deref().and_then(compute::date);
        if let Some(last) = until
            && billed.is_none_or(|b| last > b)
        {
            s.last_billed_until = Some(compute::iso(last));
            vault.save(&path, &s)?;
        }
    }
    Ok(made)
}

#[cfg(test)]
mod tests;
