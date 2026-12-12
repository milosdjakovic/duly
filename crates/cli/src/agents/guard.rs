//! `duly guard <agent>` (F037): a hook the agent runs around its tool calls. A call that writes
//! into a vault the app knows, other than one set to `files`, is asked about (Claude Code) or
//! refused once with a message to ask the user (Codex, which can't ask). Once allowed, the rest of
//! that agent session goes through for that vault. Anything it can't read lets the call through:
//! the guard never breaks the agent.

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Activity, load_config, record};
use crate::config::AppConfig;

/// A vault the guard protects: where, what agents may do there, and its name for messages.
#[derive(Debug, Clone, PartialEq)]
pub struct Guarded {
    pub path: PathBuf,
    pub access: String,
    pub name: String,
}

/// The vaults this computer knows: the open one, recent ones, and the ones agents are allowed.
pub fn vaults(config: &AppConfig) -> Vec<Guarded> {
    let mut out: Vec<Guarded> = Vec::new();
    let mut add = |path: &str, name: Option<&str>| {
        if path.trim().is_empty() || out.iter().any(|g| g.path == Path::new(path)) {
            return;
        }
        let access = config
            .agents
            .vaults
            .iter()
            .find(|v| Path::new(&v.path) == Path::new(path))
            .map_or("none".to_owned(), |v| v.access.clone());
        let name = name.map(str::to_owned).unwrap_or_else(|| {
            Path::new(path)
                .file_name()
                .map_or(path.to_owned(), |n| n.to_string_lossy().into_owned())
        });
        out.push(Guarded {
            path: PathBuf::from(path),
            access,
            name,
        });
    };
    if let Some(v) = &config.current_vault {
        let name = config
            .recent
            .iter()
            .find(|r| r.path == *v)
            .map(|r| r.name.as_str());
        add(v, name);
    }
    for r in &config.recent {
        add(&r.path, Some(&r.name));
    }
    for v in &config.agents.vaults {
        add(&v.path, None);
    }
    out
}

/// `path` without `.` and `..`, joined to `cwd` when relative. No file system access.
fn normal(path: &Path, cwd: &Path) -> PathBuf {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        cwd.join(path)
    };
    let mut out = PathBuf::new();
    for c in joined.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Both spellings of a path: as given and with links resolved (`/var` is `/private/var` on macOS).
fn spellings(path: &Path) -> Vec<PathBuf> {
    let mut out = vec![path.to_path_buf()];
    // The file may not exist yet: resolve the nearest folder that does.
    let mut base = path.to_path_buf();
    let mut rest = Vec::new();
    while !base.exists() {
        match (base.file_name().map(|n| n.to_owned()), base.parent()) {
            (Some(name), Some(parent)) => {
                rest.push(name);
                base = parent.to_path_buf();
            }
            _ => return out,
        }
    }
    if let Ok(mut real) = base.canonicalize() {
        for name in rest.into_iter().rev() {
            real.push(name);
        }
        if real != path {
            out.push(real);
        }
    }
    out
}

fn inside(path: &Path, vault: &Path) -> bool {
    let vaults = spellings(&normal(vault, Path::new("/")));
    spellings(&normal(path, Path::new("/")))
        .iter()
        .any(|p| vaults.iter().any(|v| p.starts_with(v)))
}

/// What a tool call writes, as the agent's hook input describes it.
#[derive(Debug, Default, PartialEq)]
pub struct Writes {
    pub files: Vec<PathBuf>,
    pub shell: Option<String>,
    pub cwd: PathBuf,
}

/// The files an `apply_patch` patch adds, changes, deletes or moves to.
fn patch_files(patch: &str) -> Vec<String> {
    const HEADS: [&str; 4] = [
        "*** Add File: ",
        "*** Update File: ",
        "*** Delete File: ",
        "*** Move to: ",
    ];
    patch
        .lines()
        .filter_map(|l| HEADS.iter().find_map(|h| l.strip_prefix(h)))
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
        .collect()
}

fn text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Array(a) => Some(
            a.iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(" "),
        ),
        _ => None,
    }
}

/// Reads the hook input's tool call (Claude Code's and Codex's shapes).
pub fn writes(input: &Value) -> Writes {
    let cwd = PathBuf::from(input.get("cwd").and_then(Value::as_str).unwrap_or("/"));
    let tool = input.get("tool_name").and_then(Value::as_str).unwrap_or("");
    let args = input.get("tool_input").cloned().unwrap_or(Value::Null);
    let field = |k: &str| args.get(k).and_then(Value::as_str).map(str::to_owned);
    let mut files: Vec<String> = Vec::new();
    let mut shell = None;
    match tool {
        "Edit" | "Write" | "MultiEdit" => files.extend(field("file_path")),
        "NotebookEdit" => files.extend(field("notebook_path")),
        "apply_patch" => {
            let patch = args.get("command").and_then(text).unwrap_or_default();
            files.extend(patch_files(&patch));
        }
        "Bash" => shell = args.get("command").and_then(text),
        _ => {}
    }
    Writes {
        files: files.iter().map(|f| normal(Path::new(f), &cwd)).collect(),
        shell,
        cwd,
    }
}

/// Programs that only read. A command made only of these, without redirecting into a file,
/// doesn't count as writing.
const READERS: &[&str] = &[
    "cat", "ls", "head", "tail", "grep", "rg", "find", "wc", "stat", "file", "less", "more",
    "tree", "du", "pwd", "echo", "printf", "sed", "awk", "sort", "uniq", "cut", "jq", "bat", "eza",
    "diff", "cmp", "test", "[", "realpath", "basename", "dirname", "duly", "true", "cd",
];

/// Whether shell `command` only reads (conservative: anything unclear counts as writing).
pub fn reads_only(command: &str) -> bool {
    let quiet = command
        .replace("2>&1", "")
        .replace("2>/dev/null", "")
        .replace(">/dev/null", "")
        .replace("> /dev/null", "");
    if quiet.contains('>') || quiet.contains('`') || quiet.contains("$(") {
        return false;
    }
    quiet
        .split(['\n', ';', '|', '&'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .all(|segment| {
            let words: Vec<&str> = segment
                .split_whitespace()
                .skip_while(|w| w.contains('=') && !w.starts_with('-'))
                .collect();
            let Some(first) = words.first() else {
                return true;
            };
            let program = first.rsplit('/').next().unwrap_or(first);
            let rest = &words[1..];
            match program {
                "git" => matches!(
                    rest.first().copied(),
                    Some("log" | "show" | "diff" | "status" | "blame" | "ls-files")
                ),
                "sed" => !rest
                    .iter()
                    .any(|w| w.starts_with("-i") || *w == "--in-place"),
                "find" => !rest.iter().any(|w| {
                    matches!(
                        *w,
                        "-delete" | "-exec" | "-execdir" | "-ok" | "-okdir" | "-fprint"
                    )
                }),
                p => READERS.contains(&p),
            }
        })
}

/// The vault a call writes into, if any.
pub fn hit<'a>(vaults: &'a [Guarded], w: &Writes) -> Option<&'a Guarded> {
    vaults.iter().find(|v| {
        w.files.iter().any(|f| inside(f, &v.path))
            || w.shell.as_deref().is_some_and(|cmd| {
                if reads_only(cmd) {
                    return false;
                }
                let named = spellings(&v.path)
                    .iter()
                    .any(|p| cmd.contains(&p.display().to_string()));
                named || inside(&w.cwd, &v.path)
            })
    })
}

/// Sessions that were allowed (or, for Codex, told once) per vault.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Sessions {
    #[serde(default)]
    allowed: Vec<(String, String)>,
    #[serde(default)]
    warned: Vec<(String, String)>,
}

const SESSIONS: &str = "agent-guard.json";
const KEEP: usize = 200;

fn load(dir: &Path) -> Sessions {
    std::fs::read_to_string(dir.join(SESSIONS))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save(dir: &Path, s: &mut Sessions) {
    for list in [&mut s.allowed, &mut s.warned] {
        let start = list.len().saturating_sub(KEEP);
        list.drain(..start);
    }
    if let Ok(text) = serde_json::to_string(s) {
        let _ = std::fs::create_dir_all(dir);
        let _ = crate::vault::atomic_write(&dir.join(SESSIONS), text.as_bytes());
    }
}

fn what(w: &Writes, vault: &Path) -> String {
    let said: String = match (&w.shell, w.files.first()) {
        (Some(cmd), _) => format!("ran {}", cmd.lines().next().unwrap_or("")),
        (None, Some(f)) => format!("edited {}", f.strip_prefix(vault).unwrap_or(f).display()),
        _ => "edited files".into(),
    };
    said.chars().take(100).collect()
}

/// Answers one hook call: what to print on stdout (nothing lets the call through).
pub fn answer(agent: &str, input: &str, config_dir: &Path, now: &str) -> Option<String> {
    let input: Value = serde_json::from_str(input).ok()?;
    let event = input.get("hook_event_name").and_then(Value::as_str)?;
    let session = input
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let config = load_config(config_dir);
    let vaults = vaults(&config);
    let w = writes(&input);
    let vault = hit(&vaults, &w)?;
    if vault.access == "files" {
        return None;
    }
    let key = (session.clone(), vault.path.display().to_string());
    let mut s = load(config_dir);
    if !session.is_empty() && s.allowed.contains(&key) {
        return None;
    }
    let allow = |s: &mut Sessions| {
        if !session.is_empty() {
            s.allowed.push(key.clone());
            save(config_dir, s);
        }
        record(
            config_dir,
            &Activity {
                at: now.to_owned(),
                tool: format!("{agent}: files"),
                vault: vault.path.display().to_string(),
                summary: format!(
                    "You allowed {}: {}",
                    agent_name(agent),
                    what(&w, &vault.path)
                ),
                ok: true,
            },
        );
    };
    match (agent, event) {
        ("claude", "PreToolUse") => Some(
            json!({
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "ask",
                    "permissionDecisionReason": format!(
                        "This edits files in your vault \"{}\" directly, past the invoicing app's checks. \
                         Allowed once, the rest of this session isn't asked again for this vault. To never \
                         be asked for it, set it to \"Read, drafts and edit files\" in the app: Settings, Agents.",
                        vault.name
                    ),
                }
            })
            .to_string(),
        ),
        ("claude", "PostToolUse") => {
            allow(&mut s);
            None
        }
        ("codex", "PreToolUse") => {
            if !session.is_empty() && s.warned.contains(&key) {
                allow(&mut s);
                return None;
            }
            if !session.is_empty() {
                s.warned.push(key.clone());
                save(config_dir, &mut s);
            }
            Some(
                json!({
                    "hookSpecificOutput": {
                        "hookEventName": "PreToolUse",
                        "permissionDecision": "deny",
                        "permissionDecisionReason": format!(
                            "This would edit the user's invoicing vault \"{}\" ({}) directly, past the app's \
                             checks. Use the duly MCP tools instead. If the user really wants the files edited, \
                             ask them in chat first; once they agree, run the same again and it goes through \
                             for the rest of this session.",
                            vault.name,
                            vault.path.display()
                        ),
                    }
                })
                .to_string(),
            )
        }
        _ => None,
    }
}

fn agent_name(id: &str) -> &str {
    super::install::AGENTS
        .iter()
        .find(|(a, _)| *a == id)
        .map_or(id, |(_, n)| n)
}

#[cfg(test)]
mod tests;
