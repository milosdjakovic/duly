//! The tools agents use, the same for `duly <tool>` and the MCP server. Each reads or prepares
//! drafts through the app's own core, so the app's rules apply. None sends an email; only
//! `import_invoices` numbers and marks sent, for past invoices sent elsewhere, and only where files
//! may be edited (decision 0030).

use std::path::Path;

use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Access;
use crate::invoices::{self, InvoiceSave, compute};
use crate::model::{Client, Contacts, Labeled, Line, Period};
use crate::vault::Vault;

/// A tool: its name, what it does (for the agent), its input schema, and whether it writes.
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
    pub writes: bool,
}

fn none() -> Value {
    json!({ "type": "object", "properties": {} })
}

fn range() -> Value {
    json!({
        "type": "object",
        "properties": {
            "from": { "type": "string", "description": "First issue date, YYYY-MM-DD" },
            "to": { "type": "string", "description": "Last issue date, YYYY-MM-DD" }
        },
        "required": ["from", "to"]
    })
}

/// How to turn any source into the import CSV, check it and import it (F045).
pub const IMPORT_GUIDE: &str = include_str!("import-guide.md");

fn csv_args() -> Value {
    json!({
        "type": "object",
        "properties": {
            "csv": { "type": "string", "description": "The import CSV's text" },
            "file": { "type": "string", "description": "Or the path of the import CSV file" }
        }
    })
}

pub const TOOLS: &[Tool] = &[
    Tool {
        name: "overview",
        description: "What is outstanding, overdue and invoiced this year, drafts to send, schedules to bill, VAT thresholds.",
        schema: none,
        writes: false,
    },
    Tool {
        name: "list_clients",
        description: "The clients: file name (slug), name, country, currency.",
        schema: none,
        writes: false,
    },
    Tool {
        name: "list_services",
        description: "The price list: each service's slug, name, unit and price (minor units, e.g. cents).",
        schema: none,
        writes: false,
    },
    Tool {
        name: "list_invoices",
        description: "Every invoice and draft: path, number, status, client, dates, total and outstanding amount (minor units, field owed).",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "status": { "type": "string", "description": "Only this status: draft, issued, sent, partially_paid, paid, cancelled" }
                }
            })
        },
        writes: false,
    },
    Tool {
        name: "get_invoice",
        description: "One invoice by its path (from list_invoices): its lines, totals, payments and history.",
        schema: || {
            json!({
                "type": "object",
                "properties": { "path": { "type": "string" } },
                "required": ["path"]
            })
        },
        writes: false,
    },
    Tool {
        name: "list_schedules",
        description: "Recurring invoices: each schedule's slug, client, cadence and the periods not billed yet.",
        schema: none,
        writes: false,
    },
    Tool {
        name: "invoices_csv",
        description: "Invoices issued in a range as CSV (drafts left out), as the app exports it.",
        schema: range,
        writes: false,
    },
    Tool {
        name: "report",
        description: "A report for a period (this year when none): income (billed and received by month and client), unpaid (what each client owes by how late, today) or tax (per company and rate, by date of supply). As JSON, or as the app's CSV with format csv. Amounts in minor units in JSON.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["income", "unpaid", "tax"] },
                    "from": { "type": "string", "description": "First day, YYYY-MM-DD" },
                    "to": { "type": "string", "description": "Last day, YYYY-MM-DD" },
                    "company": { "type": "string", "description": "Only this company (its slug)" },
                    "client": { "type": "string", "description": "Only this client (its slug)" },
                    "format": { "type": "string", "enum": ["json", "csv"] }
                },
                "required": ["kind"]
            })
        },
        writes: false,
    },
    Tool {
        name: "create_draft",
        description: "Prepares a draft invoice for a client. Lines come from a service (by slug) or are written out; amounts in minor units (cents). The user checks and sends it in the app.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "client": { "type": "string", "description": "The client's slug" },
                    "identity": { "type": "string", "description": "The company's slug; default: the client's" },
                    "currency": { "type": "string" },
                    "period_start": { "type": "string", "description": "YYYY-MM-DD" },
                    "period_end": { "type": "string", "description": "YYYY-MM-DD" },
                    "notes": { "type": "string" },
                    "lines": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "service": { "type": "string" },
                                "description": { "type": "string" },
                                "quantity": { "type": "number" },
                                "unit": { "type": "string" },
                                "rate": { "type": "integer", "description": "Price per unit, minor units" },
                                "amount": { "type": "integer", "description": "Line amount, minor units, when there's no rate" }
                            }
                        }
                    }
                },
                "required": ["client", "lines"]
            })
        },
        writes: true,
    },
    Tool {
        name: "bill_schedule",
        description: "Makes the drafts of a schedule's periods (start days from list_schedules; none = all to bill). The user checks and sends them in the app.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "schedule": { "type": "string" },
                    "starts": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["schedule"]
            })
        },
        writes: true,
    },
    Tool {
        name: "import_guide",
        description: "How to bring past invoices in from a spreadsheet, another app's export or anything else: the import CSV's columns, and the steps (clients, a mapping script, check_import, reconciling totals, the user's go-ahead). Read it before importing.",
        schema: none,
        writes: false,
    },
    Tool {
        name: "check_import",
        description: "Runs an import of the import CSV on a copy of the vault, changing nothing: each row with the number it would get or why it can't come in, and a summary with the invoices, paid ones and totals per currency (decimals, like 1234.50) that would come in, to reconcile with the source.",
        schema: csv_args,
        writes: false,
    },
    Tool {
        name: "import_invoices",
        description: "Imports past invoices from the import CSV as sent invoices (paid ones paid), numbered as they were; only rows that pass the check come in, and a number already in the vault is skipped. Needs the vault set to \"Read, drafts and edit files\". Run check_import and ask the user first.",
        schema: || {
            let mut s = csv_args();
            s["properties"]["source"] = json!({ "type": "string", "description": "Where the invoices came from, for their history, like \"Invoices 2025.xlsx\"" });
            s
        },
        writes: true,
    },
    Tool {
        name: "create_client",
        description: "Adds a client. Ask the user first. Returns its file name (slug), which drafts and the import CSV can use.",
        schema: || {
            json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "country": { "type": "string", "description": "ISO code, like GB" },
                    "currency": { "type": "string", "description": "Like EUR" },
                    "address": { "type": "array", "items": { "type": "string" }, "description": "Lines as printed" },
                    "email": { "type": "array", "items": { "type": "string" }, "description": "Where invoices go" },
                    "ids": { "type": "array", "items": { "type": "object", "properties": { "label": { "type": "string" }, "value": { "type": "string" } } }, "description": "Like VAT number, company number" },
                    "identity": { "type": "string", "description": "The company that bills them (its slug), when not the default" },
                    "prefix": { "type": "string", "description": "Their invoice number prefix, like EX: needed when the company numbers invoices per client" }
                },
                "required": ["name"]
            })
        },
        writes: true,
    },
];

/// A line as an agent writes it.
#[derive(Debug, Default, Deserialize)]
struct NewLine {
    service: Option<String>,
    description: Option<String>,
    quantity: Option<f64>,
    unit: Option<String>,
    rate: Option<i64>,
    amount: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct NewDraft {
    client: String,
    identity: Option<String>,
    currency: Option<String>,
    period_start: Option<String>,
    period_end: Option<String>,
    notes: Option<String>,
    #[serde(default)]
    lines: Vec<NewLine>,
}

fn json_of<T: serde::Serialize>(v: &T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

fn text_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("\"{key}\" is missing."))
}

fn day(text: &str) -> Result<NaiveDate, String> {
    compute::date(text).ok_or_else(|| format!("\"{text}\" isn't a day (YYYY-MM-DD)."))
}

/// Runs `name` with `args`. Returns its result and a few words for the activity log.
pub fn call(
    vault: &Vault,
    dir: &Path,
    access: Access,
    name: &str,
    args: &Value,
    now: &str,
    today: NaiveDate,
) -> Result<(Value, String), String> {
    let tool = TOOLS
        .iter()
        .find(|t| t.name == name)
        .ok_or_else(|| format!("There's no tool \"{name}\"."))?;
    if tool.writes && access == Access::Read {
        return Err(
            "This vault is read only for agents: allow drafts in Duly, Settings, Agents.".into(),
        );
    }
    let e = |e: crate::vault::VaultError| e.to_string();
    match name {
        "overview" => Ok((
            json_of(&crate::dashboard::build(vault, today).map_err(e)?)?,
            "Read the overview".into(),
        )),
        "list_clients" => Ok((
            json_of(&crate::clients::list(vault).map_err(e)?)?,
            "Listed clients".into(),
        )),
        "list_services" => Ok((
            json_of(&crate::services::list(vault).map_err(e)?.cards)?,
            "Listed services".into(),
        )),
        "list_invoices" => {
            let mut cards = invoices::list(vault, today).map_err(e)?;
            if let Some(s) = args.get("status").and_then(Value::as_str) {
                cards.retain(|c| c.status == s);
            }
            Ok((json_of(&cards)?, "Listed invoices".into()))
        }
        "get_invoice" => {
            let path = text_arg(args, "path")?;
            let file = invoices::load(vault, path, today).map_err(e)?;
            Ok((json_of(&file)?, format!("Read {path}")))
        }
        "list_schedules" => Ok((
            json_of(&crate::schedules::list(vault, today).map_err(e)?)?,
            "Listed schedules".into(),
        )),
        "invoices_csv" => {
            let (from, to) = (text_arg(args, "from")?, text_arg(args, "to")?);
            let csv = crate::export::invoices_csv(vault, day(from)?, day(to)?, today).map_err(e)?;
            Ok((
                Value::String(csv),
                format!("Exported invoices {from} to {to}"),
            ))
        }
        "report" => report(vault, args, today),
        "create_draft" => create_draft(vault, args, now, today),
        "bill_schedule" => {
            let slug = text_arg(args, "schedule")?;
            let starts: Vec<String> = match args.get("starts").and_then(Value::as_array) {
                Some(list) => list
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_owned))
                    .collect(),
                None => crate::schedules::list(vault, today)
                    .map_err(e)?
                    .into_iter()
                    .find(|c| c.slug == slug)
                    .map(|c| c.to_bill.into_iter().map(|p| p.start).collect())
                    .unwrap_or_default(),
            };
            let made =
                crate::schedules::generate(vault, slug, &starts, &Default::default(), now, today)
                    .map_err(e)?;
            let n = made.len();
            Ok((
                json!({ "drafts": made }),
                format!(
                    "Made {n} draft{} from {slug}",
                    if n == 1 { "" } else { "s" }
                ),
            ))
        }
        "import_guide" => Ok((
            Value::String(IMPORT_GUIDE.into()),
            "Read the import guide".into(),
        )),
        "check_import" => {
            let (text, source) = csv_text(args)?;
            let rows = invoices::import::check(dir, &text, &source, now).map_err(e)?;
            let summary = import_summary(&rows);
            let n = summary["invoices"].as_u64().unwrap_or(0);
            Ok((
                json!({ "summary": summary, "rows": rows }),
                format!(
                    "Checked an import: {n} of {} rows would come in",
                    rows.len()
                ),
            ))
        }
        "import_invoices" => {
            if access != Access::Files {
                return Err("Importing writes sent invoices: allow \"Read, drafts and edit files\" for this vault in Duly, Settings, Agents, while the import runs.".into());
            }
            let (text, mut source) = csv_text(args)?;
            if let Some(s) = args.get("source").and_then(Value::as_str) {
                source = s.to_owned();
            }
            let rows = invoices::import::run(vault, dir, &text, &source, now).map_err(e)?;
            let summary = import_summary(&rows);
            let n = summary["invoices"].as_u64().unwrap_or(0);
            Ok((
                json!({ "summary": summary, "rows": rows }),
                format!(
                    "Imported {n} invoice{} from {source}",
                    if n == 1 { "" } else { "s" }
                ),
            ))
        }
        "create_client" => create_client(vault, args),
        _ => Err(format!("There's no tool \"{name}\".")),
    }
}

/// The CSV text and where it came from: `csv`, else the file at `file`.
fn csv_text(args: &Value) -> Result<(String, String), String> {
    if let Some(t) = args.get("csv").and_then(Value::as_str) {
        return Ok((t.to_owned(), "an agent's CSV".into()));
    }
    let file = args
        .get("file")
        .and_then(Value::as_str)
        .ok_or("Give the CSV as csv (its text) or file (its path).")?;
    let text = std::fs::read_to_string(file).map_err(|err| format!("Can't read {file}: {err}"))?;
    let name = Path::new(file)
        .file_name()
        .map_or(file.to_owned(), |n| n.to_string_lossy().into_owned());
    Ok((text, name))
}

/// Minor units as a plain decimal, as the CSV writes them: 123450 EUR is "1234.50".
fn decimal(amount: i64, currency: &str) -> String {
    let digits = crate::money::minor_digits(currency);
    if digits == 0 {
        return amount.to_string();
    }
    let unit = 10i64.pow(digits);
    let sign = if amount < 0 { "-" } else { "" };
    let a = amount.abs();
    format!("{sign}{}.{:0w$}", a / unit, a % unit, w = digits as usize)
}

/// Invoices, paid ones and totals per currency of the rows that come in; the rows that don't.
fn import_summary(rows: &[invoices::import::ImportRow]) -> Value {
    let ok: Vec<_> = rows.iter().filter(|r| r.problem.is_none()).collect();
    let mut totals: Vec<(String, i64, u32)> = Vec::new();
    for r in &ok {
        match totals.iter_mut().find(|t| t.0 == r.currency) {
            Some(t) => {
                t.1 += r.amount;
                t.2 += 1;
            }
            None => totals.push((r.currency.clone(), r.amount, 1)),
        }
    }
    totals.sort();
    let numbers: Vec<&str> = ok.iter().filter_map(|r| r.given.as_deref()).collect();
    json!({
        "rows": rows.len(),
        "invoices": ok.len(),
        "paid": ok.iter().filter(|r| r.paid).count(),
        "totals": totals.iter().map(|(c, a, n)| json!({
            "currency": c,
            "total": decimal(*a, c),
            "invoices": n,
        })).collect::<Vec<_>>(),
        "numbers": numbers,
        "left_out": rows.iter().filter_map(|r| r.problem.as_ref().map(|p| json!({ "line": r.line, "problem": p }))).collect::<Vec<_>>(),
    })
}

#[derive(Deserialize)]
struct NewClient {
    name: String,
    country: Option<String>,
    currency: Option<String>,
    #[serde(default)]
    address: Vec<String>,
    #[serde(default)]
    email: Vec<String>,
    #[serde(default)]
    ids: Vec<NewId>,
    identity: Option<String>,
    prefix: Option<String>,
}

#[derive(Deserialize)]
struct NewId {
    label: String,
    value: String,
}

fn create_client(vault: &Vault, args: &Value) -> Result<(Value, String), String> {
    let c: NewClient = serde_json::from_value(args.clone())
        .map_err(|err| format!("The client isn't right: {err}"))?;
    let name = c.name.trim().to_owned();
    if let Some(x) = crate::clients::list(vault)
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|x| x.name.trim().eq_ignore_ascii_case(&name))
    {
        return Err(format!(
            "There's a client called {} already: {}.",
            x.name, x.slug
        ));
    }
    let client = Client {
        name,
        country: c.country.map(|s| s.trim().to_uppercase()),
        currency: c.currency.map(|s| s.trim().to_uppercase()),
        address: c.address,
        ids: c
            .ids
            .into_iter()
            .map(|i| Labeled {
                label: i.label,
                value: i.value,
                ..Default::default()
            })
            .collect(),
        identity: c.identity,
        numbering: c
            .prefix
            .map(|p| p.trim().to_uppercase())
            .filter(|p| !p.is_empty())
            .map(|prefix| crate::model::Numbering {
                prefix: Some(prefix),
                ..Default::default()
            }),
        contacts: (!c.email.is_empty()).then(|| Contacts {
            to: c.email,
            ..Default::default()
        }),
        ..Default::default()
    };
    match crate::clients::save(vault, None, client, None).map_err(|e| e.to_string())? {
        crate::records::SaveResult::Saved { slug, .. } => {
            Ok((json!({ "slug": slug }), format!("Added client {slug}")))
        }
        crate::records::SaveResult::ChangedOnDisk => Err("The client changed on disk.".into()),
    }
}

fn create_draft(
    vault: &Vault,
    args: &Value,
    now: &str,
    today: NaiveDate,
) -> Result<(Value, String), String> {
    let e = |e: crate::vault::VaultError| e.to_string();
    let d: NewDraft = serde_json::from_value(args.clone())
        .map_err(|err| format!("The draft isn't right: {err}"))?;
    if d.lines.is_empty() {
        return Err("Give at least one line.".into());
    }
    let period = match (&d.period_start, &d.period_end) {
        (Some(s), Some(t)) => Some(Period {
            start: compute::iso(day(s)?),
            end: compute::iso(day(t)?),
            ..Default::default()
        }),
        (None, None) => None,
        _ => return Err("Give both period_start and period_end, or neither.".into()),
    };
    let file = invoices::new_draft(vault, Some(&d.client), now, today).map_err(e)?;
    let mut inv = file.invoice.clone();
    inv.client = Some(d.client.clone());
    if d.identity.is_some() {
        inv.identity = d.identity.clone();
    }
    if d.currency.is_some() {
        inv.currency = d.currency.clone();
    }
    inv.period = period.clone();
    if d.notes.is_some() {
        inv.notes = d.notes.clone();
    }
    let currency = inv.currency.clone().or(file.computed.currency.clone());
    let mut lines = Vec::new();
    for l in d.lines {
        let mut line = match &l.service {
            Some(s) => invoices::line_from_service(
                vault,
                s,
                Some(&d.client),
                period.clone(),
                currency.as_deref(),
            )
            .map_err(e)?,
            None => Line::default(),
        };
        if let Some(t) = l.description {
            line.description = t;
        }
        if line.description.trim().is_empty() {
            return Err("Each line needs a description or a service.".into());
        }
        if l.unit.is_some() {
            line.unit = l.unit;
        }
        if l.rate.is_some() {
            line.rate = l.rate;
        }
        if l.quantity.is_some() {
            line.quantity = l.quantity;
        }
        line.amount = match (line.rate, l.amount) {
            (Some(rate), _) => compute::line_amount(line.quantity.unwrap_or(1.0), rate),
            (None, Some(a)) => a,
            (None, None) => line.amount,
        };
        lines.push(line);
    }
    inv.lines = lines;
    match invoices::save(vault, &file.path, inv, &file.revision, now, today).map_err(e)? {
        InvoiceSave::Saved { file } => {
            let total = file.computed.totals.total;
            let summary = format!("Prepared a draft for {} in {}", d.client, file.path);
            Ok((
                json!({ "path": file.path, "total": total, "currency": file.computed.currency, "note": "A draft: the user checks and sends it in Duly." }),
                summary,
            ))
        }
        InvoiceSave::ChangedOnDisk => Err("The draft changed while it was made; try again.".into()),
    }
}

/// `report`: one of the app's reports (F018), as JSON or CSV.
fn report(vault: &Vault, args: &Value, today: NaiveDate) -> Result<(Value, String), String> {
    use crate::reports::{self, ReportFilter, ReportKind};
    let e = |e: crate::vault::VaultError| e.to_string();
    let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_owned);
    let year = reports::periods(today)
        .into_iter()
        .find(|p| p.id == "this-year")
        .ok_or("No period for this year.")?;
    let filter = ReportFilter {
        from: text("from").unwrap_or(year.from),
        to: text("to").unwrap_or(year.to),
        company: text("company"),
        client: text("client"),
    };
    let kind = text_arg(args, "kind")?;
    let k = match kind {
        "income" => ReportKind::Income,
        "unpaid" => ReportKind::Unpaid,
        "tax" => ReportKind::Tax,
        other => {
            return Err(format!(
                "There's no report \"{other}\": income, unpaid or tax."
            ));
        }
    };
    let said = format!("Read the {kind} report, {} to {}", filter.from, filter.to);
    if text("format").as_deref() == Some("csv") {
        let csv = reports::csv(vault, k, &filter, today).map_err(e)?;
        return Ok((Value::String(csv), said));
    }
    let v = match k {
        ReportKind::Income => json_of(&reports::income(vault, &filter, today).map_err(e)?)?,
        ReportKind::Unpaid => json_of(&reports::unpaid(vault, &filter, today).map_err(e)?)?,
        ReportKind::Tax => json_of(&reports::tax(vault, &filter, today).map_err(e)?)?,
    };
    Ok((v, said))
}
