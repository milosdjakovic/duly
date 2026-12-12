//! Settings → Agents: the `duly` command on the PATH, and the MCP entry in each agent's own
//! settings file. Only the app's own entry is written or removed; the rest of a file stays.

use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Value, json};

/// Where the command goes: `~/.local/bin`.
pub fn bin_dir(home: &Path) -> PathBuf {
    home.join(".local").join("bin")
}

fn link_path(home: &Path) -> PathBuf {
    let name = if cfg!(windows) { "duly.cmd" } else { "duly" };
    bin_dir(home).join(name)
}

/// The command's state: `installed` (runs this app), `other` (runs another copy), `standalone`
/// (`duly` installed on its own, F047), `missing`.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct CommandState {
    pub state: String,
    pub path: String,
    /// Whether `~/.local/bin` is on the PATH this app was started with.
    pub on_path: bool,
    /// A standalone `duly`'s version, from `duly --version`; empty when not known.
    pub version: String,
}

pub fn command_state(home: &Path, exe: &Path) -> CommandState {
    command_state_in(home, exe, search_path())
}

/// The PATH to look for a standalone `duly` in. An app started from the Finder gets a short one
/// without Homebrew's folders, so on macOS those are added after it.
fn search_path() -> Option<std::ffi::OsString> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    std::env::join_paths(dirs).ok()
}

/// As `command_state`, with the PATH given (tests).
pub fn command_state_in(
    home: &Path,
    exe: &Path,
    path_var: Option<std::ffi::OsString>,
) -> CommandState {
    let link = link_path(home);
    let dirs: Vec<PathBuf> = path_var
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let on_path = dirs.iter().any(|d| *d == bin_dir(home));
    let state = |state: &str, path: &Path, version: String| CommandState {
        state: state.into(),
        path: path.display().to_string(),
        on_path,
        version,
    };
    // The app's own link (a `.cmd` on Windows): to this app, or to another copy of it.
    let linked = if cfg!(windows) {
        std::fs::read_to_string(&link)
            .ok()
            .map(|t| t.contains(&exe.display().to_string()))
    } else {
        std::fs::read_link(&link).ok().map(|t| t == exe)
    };
    match linked {
        Some(true) => return state("installed", &link, String::new()),
        // On Windows the link is `duly.cmd`, named like a standalone duly: never one itself.
        Some(false) if cfg!(windows) || !is_duly(&link) => {
            return state("other", &link, String::new());
        }
        _ => {}
    }
    // A `duly` installed on its own (F047): by its script into the same folder, or anywhere on
    // the PATH (Homebrew links it). The app uses it and never installs over it.
    let name = if cfg!(windows) { "duly.exe" } else { "duly" };
    let found = std::iter::once(bin_dir(home))
        .chain(dirs)
        .map(|d| d.join(name))
        .find(|p| p.is_file() && is_duly(p));
    match found {
        Some(p) => {
            let version = version_of(&p).unwrap_or_default();
            state("standalone", &p, version)
        }
        None => state("missing", &link, String::new()),
    }
}

/// Whether `path` (after links) is a standalone `duly`, not a copy of the app (named like it).
fn is_duly(path: &Path) -> bool {
    std::fs::canonicalize(path).is_ok_and(|real| {
        real.file_stem()
            .is_some_and(|n| n.to_string_lossy() == "duly")
    })
}

/// `duly --version` reads `duly 0.2.0`; `None` if it doesn't answer like that within two
/// seconds. Whatever is called `duly` on the PATH runs here, so one that never exits is killed
/// rather than holding Settings up.
fn version_of(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut child = std::process::Command::new(path)
        .arg("--version")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() < until => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut text = String::new();
    child.stdout.take()?.read_to_string(&mut text).ok()?;
    text.trim().strip_prefix("duly ").map(str::to_owned)
}

fn io(path: &Path, e: impl std::fmt::Display) -> String {
    format!("{}: {e}", path.display())
}

/// Makes `duly` run this app (replacing a link to another copy, never another file).
pub fn install_command(home: &Path, exe: &Path) -> Result<CommandState, String> {
    install_command_in(home, exe, search_path())
}

/// As `install_command`, with the PATH given (tests).
pub fn install_command_in(
    home: &Path,
    exe: &Path,
    path_var: Option<std::ffi::OsString>,
) -> Result<CommandState, String> {
    let link = link_path(home);
    let now = command_state_in(home, exe, path_var.clone());
    if now.state == "standalone" {
        return Err(format!(
            "duly is installed on its own at {}: the app uses it and leaves it alone.",
            now.path
        ));
    }
    std::fs::create_dir_all(bin_dir(home)).map_err(|e| io(&bin_dir(home), e))?;
    if command_state_in(home, exe, path_var.clone()).state == "other"
        && std::fs::read_link(&link).is_err()
        && !cfg!(windows)
    {
        return Err(format!(
            "{} is another program: the app leaves it alone.",
            link.display()
        ));
    }
    let _ = std::fs::remove_file(&link);
    #[cfg(unix)]
    std::os::unix::fs::symlink(exe, &link).map_err(|e| io(&link, e))?;
    #[cfg(windows)]
    crate::vault::atomic_write(&link, format!("@\"{}\" %*\r\n", exe.display()).as_bytes())
        .map_err(|e| io(&link, e))?;
    Ok(command_state_in(home, exe, path_var.clone()))
}

/// Removes the command if it's the app's.
pub fn remove_command(home: &Path, exe: &Path) -> Result<CommandState, String> {
    remove_command_in(home, exe, search_path())
}

/// As `remove_command`, with the PATH given (tests).
pub fn remove_command_in(
    home: &Path,
    exe: &Path,
    path_var: Option<std::ffi::OsString>,
) -> Result<CommandState, String> {
    let link = link_path(home);
    let ours = std::fs::read_link(&link).is_ok() || cfg!(windows) && link.exists();
    if ours {
        std::fs::remove_file(&link).map_err(|e| io(&link, e))?;
    }
    Ok(command_state_in(home, exe, path_var))
}

/// An agent the app can connect, and its state.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct AgentState {
    pub id: String,
    pub name: String,
    /// The agent's settings file the entry goes in.
    pub file: String,
    pub connected: bool,
    /// Whether the app's hook asks before the agent edits vault files (F037); `None` where the
    /// app can't add one.
    pub guard: Option<bool>,
    /// The entry, to add by hand where the app can't.
    pub snippet: String,
}

pub const AGENTS: &[(&str, &str)] = &[
    ("claude", "Claude Code"),
    ("codex", "Codex"),
    ("cursor", "Cursor"),
];

fn file_of(home: &Path, id: &str) -> PathBuf {
    match id {
        "claude" => home.join(".claude.json"),
        "codex" => home.join(".codex").join("config.toml"),
        _ => home.join(".cursor").join("mcp.json"),
    }
}

fn json_entry(exe: &Path, claude: bool) -> Value {
    let mut e = json!({ "command": exe.display().to_string(), "args": ["mcp"] });
    if claude {
        e["type"] = json!("stdio");
    }
    e
}

fn snippet(id: &str, exe: &Path) -> String {
    if id == "codex" {
        format!(
            "[mcp_servers.duly]\ncommand = {:?}\nargs = [\"mcp\"]\n",
            exe.display().to_string()
        )
    } else {
        let v = json!({ "mcpServers": { "duly": json_entry(exe, id == "claude") } });
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }
}

fn read_json(path: &Path) -> Result<Value, String> {
    match std::fs::read_to_string(path) {
        Ok(t) if t.trim().is_empty() => Ok(json!({})),
        Ok(t) => serde_json::from_str(&t).map_err(|_| {
            format!(
                "{} isn't JSON the app can read: add the entry by hand.",
                path.display()
            )
        }),
        Err(_) => Ok(json!({})),
    }
}

fn read_toml(path: &Path) -> Result<toml_edit::DocumentMut, String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .parse()
        .map_err(|_| {
            format!(
                "{} isn't TOML the app can read: add the entry by hand.",
                path.display()
            )
        })
}

fn connected(home: &Path, id: &str) -> bool {
    let path = file_of(home, id);
    if id == "codex" {
        read_toml(&path).is_ok_and(|d| d.get("mcp_servers").and_then(|s| s.get("duly")).is_some())
    } else {
        read_json(&path).is_ok_and(|v| v.get("mcpServers").and_then(|s| s.get("duly")).is_some())
    }
}

pub fn agents(home: &Path, exe: &Path) -> Vec<AgentState> {
    AGENTS
        .iter()
        .map(|(id, name)| AgentState {
            id: (*id).into(),
            name: (*name).into(),
            file: file_of(home, id).display().to_string(),
            connected: connected(home, id),
            guard: guarded(home, id),
            snippet: snippet(id, exe),
        })
        .collect()
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| io(dir, e))?;
    }
    crate::vault::atomic_write(path, text.as_bytes()).map_err(|e| io(path, e))
}

/// Adds (`on`) or removes the app's MCP entry in agent `id`'s settings file.
pub fn connect(home: &Path, exe: &Path, id: &str, on: bool) -> Result<Vec<AgentState>, String> {
    if !AGENTS.iter().any(|(a, _)| *a == id) {
        return Err(format!("The app doesn't know the agent \"{id}\"."));
    }
    let path = file_of(home, id);
    if !on && !path.exists() {
        set_guard(home, exe, id, false)?;
        return Ok(agents(home, exe));
    }
    if id == "codex" {
        let mut doc = read_toml(&path)?;
        if on {
            if doc.get("mcp_servers").is_none() {
                let mut t = toml_edit::Table::new();
                t.set_implicit(true);
                doc.insert("mcp_servers", toml_edit::Item::Table(t));
            }
            let mut entry = toml_edit::Table::new();
            entry.insert("command", toml_edit::value(exe.display().to_string()));
            let mut args = toml_edit::Array::new();
            args.push("mcp");
            entry.insert("args", toml_edit::value(args));
            doc["mcp_servers"]["duly"] = toml_edit::Item::Table(entry);
        } else if let Some(s) = doc
            .get_mut("mcp_servers")
            .and_then(|s| s.as_table_like_mut())
        {
            s.remove("duly");
        }
        write(&path, &doc.to_string())?;
    } else {
        let mut v = read_json(&path)?;
        let Some(obj) = v.as_object_mut() else {
            return Err(format!(
                "{} isn't a settings object: add the entry by hand.",
                path.display()
            ));
        };
        if on {
            let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
            let Some(servers) = servers.as_object_mut() else {
                return Err(format!(
                    "mcpServers in {} isn't an object: add the entry by hand.",
                    path.display()
                ));
            };
            servers.insert("duly".into(), json_entry(exe, id == "claude"));
        } else if let Some(servers) = obj.get_mut("mcpServers").and_then(Value::as_object_mut) {
            servers.remove("duly");
        }
        write(
            &path,
            &(serde_json::to_string_pretty(&v).unwrap_or_default() + "\n"),
        )?;
    }
    set_guard(home, exe, id, on)?;
    Ok(agents(home, exe))
}

/// The agents the guard hook can be added to (F037), with the tools it watches.
const GUARDED: &[(&str, &[&str], &str)] = &[
    (
        "claude",
        &["PreToolUse", "PostToolUse"],
        "Edit|Write|MultiEdit|NotebookEdit|Bash",
    ),
    ("codex", &["PreToolUse"], "^(Bash|apply_patch)$"),
];

/// Where agent `id`'s hooks go: Claude Code's user settings; Codex's `hooks.json` when there is
/// one (it warns when one place mixes both formats), else its `config.toml`.
fn hooks_file(home: &Path, id: &str) -> PathBuf {
    if id == "claude" {
        return home.join(".claude").join("settings.json");
    }
    let json = home.join(".codex").join("hooks.json");
    if json.exists() {
        json
    } else {
        file_of(home, id)
    }
}

fn guard_command(exe: &Path, id: &str) -> String {
    format!("\"{}\" guard {id}", exe.display())
}

fn is_ours(command: Option<&str>, id: &str) -> bool {
    command.is_some_and(|c| c.trim_end().ends_with(&format!(" guard {id}")))
}

/// Whether the app's hook is in agent `id`'s settings; `None` where it can't be added.
pub fn guarded(home: &Path, id: &str) -> Option<bool> {
    let (_, events, _) = GUARDED.iter().find(|(a, _, _)| *a == id)?;
    let path = hooks_file(home, id);
    let has = |cmds: Vec<String>| cmds.iter().any(|c| is_ours(Some(c), id));
    Some(if path.extension().is_some_and(|e| e == "toml") {
        read_toml(&path).is_ok_and(|d| {
            has(d
                .get("hooks")
                .and_then(|h| h.get(events[0]))
                .and_then(|e| e.as_array_of_tables())
                .into_iter()
                .flatten()
                .flat_map(|entry| {
                    entry
                        .get("hooks")
                        .and_then(|h| h.as_array_of_tables())
                        .into_iter()
                        .flatten()
                        .filter_map(|h| h.get("command").and_then(|c| c.as_str()))
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .collect())
        })
    } else {
        read_json(&path).is_ok_and(|v| {
            has(v["hooks"][events[0]]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|e| e["hooks"].as_array().cloned().unwrap_or_default())
                .filter_map(|h| h["command"].as_str().map(str::to_owned))
                .collect())
        })
    })
}

/// Adds (`on`) or removes the app's guard hook in agent `id`'s settings; others' hooks stay.
pub fn set_guard(home: &Path, exe: &Path, id: &str, on: bool) -> Result<(), String> {
    let Some((_, events, matcher)) = GUARDED.iter().find(|(a, _, _)| *a == id) else {
        return Ok(());
    };
    let path = hooks_file(home, id);
    if !on && !path.exists() {
        return Ok(());
    }
    let command = guard_command(exe, id);
    if path.extension().is_some_and(|e| e == "toml") {
        let mut doc = read_toml(&path)?;
        let bad = || {
            format!(
                "hooks in {} aren't in a form the app can change: edit them by hand.",
                path.display()
            )
        };
        if doc.get("hooks").is_none() && on {
            let mut t = toml_edit::Table::new();
            t.set_implicit(true);
            doc.insert("hooks", toml_edit::Item::Table(t));
        }
        if let Some(hooks) = doc.get_mut("hooks") {
            let hooks = hooks.as_table_mut().ok_or_else(bad)?;
            for event in *events {
                if hooks.get(event).is_none() && on {
                    hooks.insert(
                        event,
                        toml_edit::Item::ArrayOfTables(toml_edit::ArrayOfTables::new()),
                    );
                }
                let Some(list) = hooks.get_mut(event) else {
                    continue;
                };
                let list = list.as_array_of_tables_mut().ok_or_else(bad)?;
                let mut keep = toml_edit::ArrayOfTables::new();
                for entry in list.iter() {
                    let mut entry = entry.clone();
                    if let Some(inner) = entry
                        .get_mut("hooks")
                        .and_then(|h| h.as_array_of_tables_mut())
                    {
                        let before = inner.len();
                        inner.retain(|h| !is_ours(h.get("command").and_then(|c| c.as_str()), id));
                        if inner.is_empty() && before > 0 {
                            continue;
                        }
                    }
                    keep.push(entry);
                }
                if on {
                    let mut hook = toml_edit::Table::new();
                    hook.insert("type", toml_edit::value("command"));
                    hook.insert("command", toml_edit::value(command.clone()));
                    hook.insert("timeout", toml_edit::value(10));
                    hook.insert(
                        "statusMessage",
                        toml_edit::value("Checking for edits to an invoicing vault"),
                    );
                    let mut inner = toml_edit::ArrayOfTables::new();
                    inner.push(hook);
                    let mut entry = toml_edit::Table::new();
                    entry.insert("matcher", toml_edit::value(*matcher));
                    entry.insert("hooks", toml_edit::Item::ArrayOfTables(inner));
                    keep.push(entry);
                }
                if keep.is_empty() {
                    hooks.remove(event);
                } else {
                    *list = keep;
                }
            }
            if hooks.is_empty() {
                doc.remove("hooks");
            }
        }
        return write(&path, &doc.to_string());
    }
    let mut v = read_json(&path)?;
    let bad = || {
        format!(
            "hooks in {} aren't in a form the app can change: edit them by hand.",
            path.display()
        )
    };
    let obj = v.as_object_mut().ok_or_else(bad)?;
    if on {
        obj.entry("hooks").or_insert_with(|| json!({}));
    }
    if let Some(hooks) = obj.get_mut("hooks") {
        let hooks = hooks.as_object_mut().ok_or_else(bad)?;
        for event in *events {
            if on {
                hooks.entry(*event).or_insert_with(|| json!([]));
            }
            let Some(list) = hooks.get_mut(*event) else {
                continue;
            };
            let list = list.as_array_mut().ok_or_else(bad)?;
            list.retain_mut(|entry| {
                let Some(inner) = entry.get_mut("hooks").and_then(Value::as_array_mut) else {
                    return true;
                };
                let before = inner.len();
                inner.retain(|h| !is_ours(h["command"].as_str(), id));
                !(inner.is_empty() && before > 0)
            });
            if on {
                list.push(json!({
                    "matcher": matcher,
                    "hooks": [{ "type": "command", "command": command }],
                }));
            }
            if list.is_empty() {
                hooks.remove(*event);
            }
        }
        if hooks.is_empty() {
            obj.remove("hooks");
        }
    }
    write(
        &path,
        &(serde_json::to_string_pretty(&v).unwrap_or_default() + "\n"),
    )
}
