//! `duly <command>`: the tools from a terminal, results as JSON on stdout (CSV as text).
//! `duly mcp` serves them to an agent over MCP. Any other start opens the window.

use std::path::Path;

use serde_json::{Map, Value};

use super::tools::{self, TOOLS};
use super::{Activity, gate, load_config, record, say};

const HELP: &str = "duly: the invoicing app's tools, for you and your agents.

  duly mcp                         an MCP server over stdio, for agents
  duly status                      whether agents may use the app, and which vault
  duly agents                      turn agents on or off and choose their vaults (`duly agents help`)
  duly guard claude|codex          the hook that asks before an agent edits vault files
                                   (added by Settings, Agents; reads the hook's JSON on stdin)
  duly <tool> [--key value]        run a tool; --vault PATH picks a vault, --json '{...}' gives
                                   all arguments at once

Turn agents on and choose vaults with `duly agents`, or in the app: Settings, Agents.
Tools:";

/// Whether `args` (without the program name) ask for the command line rather than the window.
pub fn wanted(args: &[String]) -> bool {
    let Some(first) = args.first() else {
        return false;
    };
    let name = first.replace('-', "_");
    matches!(
        first.as_str(),
        "mcp" | "status" | "agents" | "guard" | "help" | "--help" | "-h" | "--version"
    ) || TOOLS.iter().any(|t| t.name == name)
}

/// The arguments after the tool's name as JSON: `--key value`, numbers and lists read as JSON.
fn arguments(rest: &[String]) -> Result<(Map<String, Value>, Option<String>), String> {
    let mut map = Map::new();
    let mut vault = None;
    let mut i = 0;
    while i < rest.len() {
        let key = rest[i].strip_prefix("--").ok_or_else(|| {
            format!(
                "\"{}\" isn't an option: options look like --key value.",
                rest[i]
            )
        })?;
        let value = rest
            .get(i + 1)
            .ok_or_else(|| format!("--{key} needs a value."))?;
        match key {
            "vault" => vault = Some(value.clone()),
            "json" => match serde_json::from_str::<Value>(value) {
                Ok(Value::Object(m)) => map.extend(m),
                _ => return Err("--json takes an object, like '{\"client\": \"acme\"}'.".into()),
            },
            _ => {
                let v = serde_json::from_str::<Value>(value)
                    .ok()
                    .filter(|v| !v.is_string())
                    .unwrap_or_else(|| Value::String(value.clone()));
                map.insert(key.replace('-', "_"), v);
            }
        }
        i += 2;
    }
    Ok((map, vault))
}

/// Runs the command; returns the exit code. `out` receives results, messages go to stderr.
pub fn run(
    args: &[String],
    config_dir: &Path,
    out: &mut dyn std::io::Write,
    now: &str,
    today: chrono::NaiveDate,
) -> i32 {
    let Some(first) = args.first() else { return 2 };
    match first.as_str() {
        "help" | "--help" | "-h" => {
            let _ = writeln!(out, "{HELP}");
            for t in TOOLS {
                let _ = writeln!(
                    out,
                    "  {:<16} {}{}",
                    t.name.replace('_', "-"),
                    t.description,
                    if t.writes { " (drafts)" } else { "" }
                );
            }
            return 0;
        }
        "--version" => {
            let _ = writeln!(out, "duly {}", env!("CARGO_PKG_VERSION"));
            return 0;
        }
        _ => {}
    }
    if first == "agents" {
        return super::manage::run(&args[1..], config_dir, out, &mut super::manage::ask_person);
    }
    let config = load_config(config_dir);
    if first == "status" {
        let (_, vault) = match arguments(&args[1..]) {
            Ok(x) => x,
            Err(e) => {
                say(&e);
                return 2;
            }
        };
        return match gate(&config, vault.as_deref()) {
            Ok((_, access, path)) => {
                let what = match access {
                    super::Access::Read => "read only",
                    super::Access::Drafts => "read and prepare drafts",
                    super::Access::Files => "read, prepare drafts and edit files",
                };
                let _ = writeln!(out, "Agents are on. Vault: {path} ({what}).");
                0
            }
            Err(e) => {
                say(&e);
                1
            }
        };
    }
    let name = first.replace('-', "_");
    let (map, vault) = match arguments(&args[1..]) {
        Ok(x) => x,
        Err(e) => {
            say(&e);
            return 2;
        }
    };
    let (v, access, path) = match gate(&config, vault.as_deref()) {
        Ok(x) => x,
        Err(e) => {
            say(&e);
            return 1;
        }
    };
    let r = tools::call(
        &v,
        std::path::Path::new(&path),
        access,
        &name,
        &Value::Object(map),
        now,
        today,
    );
    let (ok, summary) = match &r {
        Ok((_, s)) => (true, s.clone()),
        Err(e) => (false, e.clone()),
    };
    if ok && tools::TOOLS.iter().any(|t| t.name == name && t.writes) {
        super::commit_step(&config, config_dir, &path, &summary, now);
    }
    record(
        config_dir,
        &Activity {
            at: now.to_owned(),
            tool: name,
            vault: path,
            summary,
            ok,
        },
    );
    match r {
        Ok((Value::String(s), _)) => {
            let _ = write!(out, "{s}");
            0
        }
        Ok((value, _)) => {
            let _ = writeln!(
                out,
                "{}",
                serde_json::to_string_pretty(&value).unwrap_or_default()
            );
            0
        }
        Err(e) => {
            say(&e);
            1
        }
    }
}
