//! `duly agents` (F047, decision 0031): which vaults agents may use, set from a terminal, for a
//! machine without the app (a server) or for whoever prefers it. The same settings as
//! Settings → Agents. Giving access asks the person at the terminal; taking it away never asks.

use std::io::Write;
use std::path::Path;

use crate::config::{AgentVault, ConfigStore};

const USAGE: &str = "\
duly agents                       whether agents are on, and the vaults they may use
duly agents on | off              let agents use the app, or stop them
duly agents allow PATH [--access read|drafts|files]
                                  let agents use the vault at PATH (read only by default)
duly agents remove PATH           stop agents using the vault at PATH
Turning agents on and allowing a vault ask you to type yes in a terminal.";

fn access_words(access: &str) -> &'static str {
    match access {
        "drafts" => "read and prepare drafts",
        "files" => "read, prepare drafts and edit files",
        _ => "read only",
    }
}

/// Runs `duly agents <args>`; `ask` puts a question to the person at the terminal (an error when
/// there is none, e.g. an agent ran the command). Returns the exit code.
pub fn run(
    args: &[String],
    config_dir: &Path,
    out: &mut dyn Write,
    ask: &mut dyn FnMut(&str) -> Result<bool, String>,
) -> i32 {
    let store = ConfigStore::new(config_dir);
    let (mut config, warning) = store.load(&duly_core::clock::stamp());
    if let Some(w) = warning {
        super::say(&w);
    }
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let change = match words.as_slice() {
        [] => {
            let a = &config.agents;
            let _ = if a.enabled {
                writeln!(out, "Agents are on.")
            } else {
                writeln!(out, "Agents are off. `duly agents on` turns them on.")
            };
            if a.vaults.is_empty() {
                let _ = writeln!(out, "No vaults allowed. `duly agents allow PATH` adds one.");
            }
            for v in &a.vaults {
                let _ = writeln!(out, "  {}  {}", v.path, access_words(&v.access));
            }
            return 0;
        }
        ["help" | "--help" | "-h"] => {
            let _ = writeln!(out, "{USAGE}");
            return 0;
        }
        ["on"] => {
            let question = "Let agents use the app, on the vaults you allowed?";
            if !confirmed(ask, question) {
                return 1;
            }
            config.agents.enabled = true;
            "Agents are on.".to_owned()
        }
        ["off"] => {
            config.agents.enabled = false;
            "Agents are off.".to_owned()
        }
        ["allow", path, rest @ ..] => {
            let access = match rest {
                [] => "read",
                ["--access", a @ ("read" | "drafts" | "files")] => a,
                _ => {
                    super::say(&format!(
                        "\"{}\" isn't an access: use --access read, drafts or files.",
                        rest.join(" ")
                    ));
                    return 2;
                }
            };
            let Ok(full) = std::path::absolute(path) else {
                super::say(&format!("{path} isn't a folder."));
                return 1;
            };
            if !full.join("vault.toml").is_file() {
                super::say(&format!(
                    "{} isn't a vault: it has no vault.toml.",
                    full.display()
                ));
                return 1;
            }
            // Stored as the real folder, so `..` or a link in the path never makes a second entry.
            let full = super::real_path(&full.display().to_string())
                .unwrap_or_else(|| full.display().to_string());
            let question = format!(
                "Let agents use the vault at {full} ({})?",
                access_words(access)
            );
            if !confirmed(ask, &question) {
                return 1;
            }
            match config
                .agents
                .vaults
                .iter_mut()
                .find(|v| super::same_folder(&v.path, &full))
            {
                Some(v) => v.access = access.to_owned(),
                None => config.agents.vaults.push(AgentVault {
                    path: full.clone(),
                    access: access.to_owned(),
                    ..Default::default()
                }),
            }
            let mut said = format!("Agents may use {full}: {}.", access_words(access));
            if !config.agents.enabled {
                said.push_str(" Agents are off: `duly agents on` turns them on.");
            }
            said
        }
        ["remove", path] => {
            let full = std::path::absolute(path)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| (*path).to_owned());
            let before = config.agents.vaults.len();
            config
                .agents
                .vaults
                .retain(|v| !super::same_folder(&v.path, &full) && v.path != *path);
            if config.agents.vaults.len() == before {
                let _ = writeln!(out, "Agents weren't allowed {full}.");
                return 0;
            }
            format!("Agents may no longer use {full}.")
        }
        _ => {
            super::say(&format!(
                "Unknown: duly agents {}\n\n{USAGE}",
                words.join(" ")
            ));
            return 2;
        }
    };
    if let Err(e) = store.save(&config) {
        super::say(&e);
        return 1;
    }
    let _ = writeln!(out, "{change}");
    0
}

fn confirmed(ask: &mut dyn FnMut(&str) -> Result<bool, String>, question: &str) -> bool {
    match ask(question) {
        Ok(true) => true,
        Ok(false) => {
            super::say("Nothing changed.");
            false
        }
        Err(e) => {
            super::say(&e);
            false
        }
    }
}

/// Asks the person at the terminal. Refuses when stdin isn't a terminal, so an agent or a pipe
/// (`yes | duly agents on`) can't give itself access.
pub fn ask_person(question: &str) -> Result<bool, String> {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() {
        return Err(
            "This gives agents access, so it asks you to confirm: run it yourself, in a \
             terminal, not through an agent or a pipe. Nothing changed."
                .into(),
        );
    }
    eprint!("{question} Type yes to confirm: ");
    let _ = std::io::stderr().flush();
    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    Ok(line.trim() == "yes")
}
