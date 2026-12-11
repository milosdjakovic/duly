//! The tools agents use, the same for `duly <tool>` and the MCP server. Each reads or prepares
//! drafts through the app's own core, so the app's rules apply. None sends, numbers or locks.

use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Access;
use crate::invoices::{self, InvoiceSave, compute};
use crate::model::{Line, Period};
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
        _ => Err(format!("There's no tool \"{name}\".")),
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
