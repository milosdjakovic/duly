//! `duly mcp`: a Model Context Protocol server over stdio (JSON-RPC 2.0, one message per line).
//! The switch and the vault's access are read again at every call, so turning agents off in the
//! app stops them at their next call.

use std::io::{BufRead, Write};
use std::path::Path;

use chrono::NaiveDate;
use serde_json::{Value, json};

use super::tools::{self, TOOLS};
use super::{Activity, commit_step, gate, load_config, record};

const PROTOCOL: &str = "2025-06-18";

/// What agents are told when they connect (F037); Settings → Agents shows the same text.
pub const INSTRUCTIONS: &str = "\
Duly is the user's invoicing app. Their data lives in a vault: a folder of TOML files the app reads \
and writes with its own checks (numbering, totals, tax, locked sent invoices).

Use these tools for everything:
- Look things up with overview, list_clients, list_services, list_invoices, get_invoice, \
list_schedules and invoices_csv.
- Prepare invoices with create_draft, or bill_schedule for a recurring one, when the vault allows \
drafts. A draft waits in the app; the user checks, numbers and sends it there.
- Bring past invoices in from a spreadsheet, another app or anything else with import_guide, \
create_client, check_import and import_invoices: read import_guide first, and import only after \
check_import's totals match the source and the user says so.
- Every change a tool makes is one step in the vault's history, when the user keeps it.
- Amounts are integers in minor units (cents): 1250 is 12.50.
- Nothing here sends, numbers, locks or deletes an invoice, apart from import_invoices bringing \
in ones already sent elsewhere: leave the rest to the user in the app.

Never edit the vault's files directly (with file edits, patches or shell commands) unless the user \
asks you to. If they do, tell them it skips the app's checks first, then do it. The app may ask \
them to confirm once per session, and it records every change in the vault's history.

If a tool says agents are off or the vault isn't allowed, tell the user where to change it: \
Settings, Agents, in the app, or `duly agents` in their own terminal. Never run `duly agents` \
yourself to grant access, and don't work around it.";

/// Answers `message`; `None` for a notification (no id).
pub fn answer(
    message: &Value,
    config_dir: &Path,
    vault: Option<&str>,
    now: &str,
    today: NaiveDate,
) -> Option<Value> {
    let id = message.get("id")?.clone();
    let method = message
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "duly", "version": env!("CARGO_PKG_VERSION") },
            "instructions": INSTRUCTIONS,
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({
            "tools": TOOLS.iter().map(|t| json!({
                "name": t.name,
                "description": t.description,
                "inputSchema": (t.schema)(),
            })).collect::<Vec<_>>()
        })),
        "tools/call" => Ok(call(&params, config_dir, vault, now, today)),
        _ => Err(json!({ "code": -32601, "message": format!("Unknown method {method}") })),
    };
    Some(match result {
        Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
        Err(e) => json!({ "jsonrpc": "2.0", "id": id, "error": e }),
    })
}

fn call(
    params: &Value,
    config_dir: &Path,
    vault: Option<&str>,
    now: &str,
    today: NaiveDate,
) -> Value {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let config = load_config(config_dir);
    let wanted = args.get("vault").and_then(Value::as_str).or(vault);
    let outcome = gate(&config, wanted).and_then(|(v, access, path)| {
        let r = tools::call(&v, Path::new(&path), access, name, &args, now, today);
        let (ok, summary) = match &r {
            Ok((_, s)) => (true, s.clone()),
            Err(e) => (false, e.clone()),
        };
        if ok && TOOLS.iter().any(|t| t.name == name && t.writes) {
            commit_step(&config, config_dir, &path, &summary, now);
        }
        record(
            config_dir,
            &Activity {
                at: now.to_owned(),
                tool: name.to_owned(),
                vault: path,
                summary,
                ok,
            },
        );
        r
    });
    match outcome {
        Ok((value, _)) => {
            let text = match value {
                Value::String(s) => s,
                v => serde_json::to_string_pretty(&v).unwrap_or_default(),
            };
            json!({ "content": [{ "type": "text", "text": text }], "isError": false })
        }
        Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
    }
}

/// Serves until the input ends.
pub fn serve(
    input: impl BufRead,
    mut output: impl Write,
    config_dir: &Path,
    vault: Option<&str>,
    now: impl Fn() -> String,
    today: impl Fn() -> NaiveDate,
) {
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(m) => answer(&m, config_dir, vault, &now(), today()),
            Err(_) => Some(
                json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } }),
            ),
        };
        if let Some(r) = reply {
            let _ = writeln!(output, "{r}");
            let _ = output.flush();
        }
    }
}
