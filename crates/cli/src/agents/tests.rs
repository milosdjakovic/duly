use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::*;
use crate::config::AgentVault;
use crate::invoices;
use duly_core::testing::{day, sample};

const NOW: &str = "2026-12-09T10:00:00+01:00";

/// A config folder whose app config allows `vault` with `access` (or has agents off).
fn config(dir: &Path, vault: &Path, enabled: bool, access: &str) {
    let mut c = AppConfig {
        current_vault: Some(vault.display().to_string()),
        ..Default::default()
    };
    c.agents = AgentsConfig {
        enabled,
        vaults: vec![AgentVault {
            path: vault.display().to_string(),
            access: access.into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    ConfigStore::new(dir).save(&c).unwrap();
}

fn cli(args: &[&str], cfg: &Path) -> (i32, String) {
    let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
    let mut out = Vec::new();
    let code = cli::run(&args, cfg, &mut out, NOW, day("2026-12-09"));
    (code, String::from_utf8(out).unwrap())
}

// scenario: AGENT-01
#[test]
fn with_agents_off_or_a_vault_not_allowed_nothing_is_read() {
    let (dir, _v) = sample();
    let cfg = tempfile::tempdir().unwrap();
    config(cfg.path(), dir.path(), false, "drafts");
    let (code, out) = cli(&["list-invoices"], cfg.path());
    assert_eq!((code, out.as_str()), (1, ""));
    let err = gate(&load_config(cfg.path()), None).err().unwrap();
    assert!(err.contains("Settings, Agents"), "{err}");

    config(cfg.path(), dir.path(), true, "drafts");
    let other = tempfile::tempdir().unwrap();
    let err = gate(
        &load_config(cfg.path()),
        Some(&other.path().display().to_string()),
    )
    .err()
    .unwrap();
    assert!(err.contains("may not use the vault"), "{err}");
    config(cfg.path(), dir.path(), true, "none");
    assert!(gate(&load_config(cfg.path()), None).is_err());
}

// scenario: AGENT-02
#[test]
fn an_agent_reads_and_prepares_a_draft_only_where_drafts_are_allowed() {
    let (dir, vault) = sample();
    let cfg = tempfile::tempdir().unwrap();
    config(cfg.path(), dir.path(), true, "read");
    let (code, out) = cli(&["list-invoices"], cfg.path());
    assert_eq!(code, 0);
    let cards: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(cards[0]["number"], "AS-37/2026");
    let (code, _) = cli(
        &[
            "create-draft",
            "--json",
            r#"{"client":"example-tech","lines":[{"description":"Review","amount":5000}]}"#,
        ],
        cfg.path(),
    );
    assert_eq!(code, 1, "read only");
    assert!(
        invoices::list(&vault, day("2026-12-09"))
            .unwrap()
            .iter()
            .all(|c| c.status != "draft")
    );

    config(cfg.path(), dir.path(), true, "drafts");
    let (code, out) = cli(
        &[
            "create-draft",
            "--client",
            "example-tech",
            "--lines",
            r#"[{"service":"software-development","quantity":2},{"description":"Hosting","amount":5000}]"#,
        ],
        cfg.path(),
    );
    assert_eq!(code, 0, "{out}");
    let made: Value = serde_json::from_str(&out).unwrap();
    let path = made["path"].as_str().unwrap();
    assert!(path.starts_with("drafts/"));
    let file = invoices::load(&vault, path, day("2026-12-09")).unwrap();
    assert_eq!(file.invoice.status, "draft", "never numbered or sent");
    assert_eq!(file.invoice.lines.len(), 2);
    assert_eq!(file.invoice.lines[0].amount, 50000);
    assert_eq!(file.computed.totals.subtotal, 55000);

    let log = recent(cfg.path(), 10);
    assert_eq!(log[0].tool, "create_draft");
    assert!(
        log[0].ok && log[0].summary.contains("example-tech"),
        "{:?}",
        log[0]
    );
    assert!(!log[1].ok, "the refused one is there too");
}

#[test]
fn no_tool_sends_numbers_or_locks() {
    let names: Vec<&str> = tools::TOOLS.iter().map(|t| t.name).collect();
    assert_eq!(
        names,
        [
            "overview",
            "list_clients",
            "list_services",
            "list_invoices",
            "get_invoice",
            "list_schedules",
            "invoices_csv",
            "report",
            "create_draft",
            "bill_schedule",
            "import_guide",
            "check_import",
            "import_invoices",
            "create_client"
        ]
    );
    let writes: Vec<&str> = tools::TOOLS
        .iter()
        .filter(|t| t.writes)
        .map(|t| t.name)
        .collect();
    // The one that numbers and marks sent: past invoices, sent elsewhere already, kept as they
    // were; only where files may be edited (IMP-08, decision 0030). Nothing sends an email.
    assert_eq!(
        writes,
        [
            "create_draft",
            "bill_schedule",
            "import_invoices",
            "create_client"
        ]
    );
}

// scenario: AGENT-03
#[test]
fn the_mcp_server_lists_and_runs_tools_and_stops_when_turned_off() {
    let (dir, _v) = sample();
    let cfg = tempfile::tempdir().unwrap();
    config(cfg.path(), dir.path(), true, "read");
    let input = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_clients","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"nope"}),
    ]
    .iter()
    .map(Value::to_string)
    .collect::<Vec<_>>()
    .join("\n");
    let mut out = Vec::new();
    mcp::serve(
        input.as_bytes(),
        &mut out,
        cfg.path(),
        None,
        || NOW.to_owned(),
        || day("2026-12-09"),
    );
    let replies: Vec<Value> = String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies.len(), 4, "no reply to a notification");
    assert_eq!(replies[0]["result"]["serverInfo"]["name"], "duly");
    assert_eq!(
        replies[1]["result"]["tools"].as_array().unwrap().len(),
        tools::TOOLS.len()
    );
    assert_eq!(replies[2]["result"]["isError"], false);
    assert!(
        replies[2]["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("EXAMPLE TECHNOLOGIES LTD")
    );
    assert_eq!(replies[3]["error"]["code"], -32601);

    config(cfg.path(), dir.path(), false, "read");
    let call =
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"list_clients"}});
    let r = mcp::answer(&call, cfg.path(), None, NOW, day("2026-12-09")).unwrap();
    assert_eq!(r["result"]["isError"], true);
    assert!(
        r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Agents are off")
    );
}

#[test]
fn the_command_line_is_only_for_its_own_words() {
    let s = |a: &[&str]| a.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
    assert!(cli::wanted(&s(&["mcp"])));
    assert!(cli::wanted(&s(&["agents", "on"])));
    assert!(cli::wanted(&s(&["list-invoices", "--status", "sent"])));
    assert!(!cli::wanted(&s(&[])));
    assert!(!cli::wanted(&s(&["-psn_0_12345"])));
    let cfg = tempfile::tempdir().unwrap();
    let (code, out) = cli(&["help"], cfg.path());
    assert_eq!(code, 0);
    assert!(out.contains("create-draft"));
    let (code, _) = cli(&["list-invoices", "stray"], cfg.path());
    assert_eq!(code, 2);
}

// scenario: AGENT-04
#[test]
fn installing_the_command_and_connecting_agents_touch_only_their_own_entries() {
    let home = tempfile::tempdir().unwrap();
    let exe = home.path().join("Duly.app/Contents/MacOS/Duly");
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, "").unwrap(); // allow-direct-write
    // No PATH: a `duly` installed on this machine mustn't change the test.
    assert_eq!(
        install::command_state_in(home.path(), &exe, None).state,
        "missing"
    );
    assert_eq!(
        install::install_command_in(home.path(), &exe, None)
            .unwrap()
            .state,
        "installed"
    );
    assert_eq!(
        install::remove_command_in(home.path(), &exe, None)
            .unwrap()
            .state,
        "missing"
    );

    let claude = home.path().join(".claude.json");
    fs::write(&claude, "{\n  \"zeta\": 1,\n  \"mcpServers\": { \"other\": { \"command\": \"x\" } },\n  \"alpha\": 2\n}\n").unwrap(); // allow-direct-write
    let codex = home.path().join(".codex/config.toml");
    fs::create_dir_all(codex.parent().unwrap()).unwrap();
    fs::write(&codex, "# mine\nmodel = \"o3\"\n").unwrap(); // allow-direct-write

    for id in ["claude", "codex", "cursor"] {
        let states = install::connect(home.path(), &exe, id, true).unwrap();
        assert!(
            states.iter().find(|a| a.id == id).unwrap().connected,
            "{id}"
        );
    }
    let text = fs::read_to_string(&claude).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["mcpServers"]["duly"]["args"], json!(["mcp"]));
    assert_eq!(v["mcpServers"]["other"]["command"], "x");
    assert!(
        text.find("zeta").unwrap() < text.find("alpha").unwrap(),
        "order kept: {text}"
    );
    let toml = fs::read_to_string(&codex).unwrap();
    assert!(
        toml.starts_with("# mine\nmodel = \"o3\"\n") && toml.contains("[mcp_servers.duly]"),
        "{toml}"
    );

    install::connect(home.path(), &exe, "claude", false).unwrap();
    install::connect(home.path(), &exe, "codex", false).unwrap();
    let v: Value = serde_json::from_str(&fs::read_to_string(&claude).unwrap()).unwrap();
    assert!(v["mcpServers"].get("duly").is_none() && v["mcpServers"].get("other").is_some());
    assert_eq!(v["zeta"], 1);
    assert!(!fs::read_to_string(&codex).unwrap().contains("duly"));
    // Disconnecting an agent that has no file leaves none.
    let empty = tempfile::tempdir().unwrap();
    install::connect(empty.path(), &exe, "cursor", false).unwrap();
    assert!(!empty.path().join(".cursor").exists());
}

// scenario: AGENT-08
#[test]
fn the_guard_hook_comes_and_goes_with_the_agent_and_leaves_my_hooks_alone() {
    let home = tempfile::tempdir().unwrap();
    let exe = home.path().join("Duly.app/Contents/MacOS/Duly");
    let settings = home.path().join(".claude/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    let mine = "{\n  \"theme\": \"dark\",\n  \"hooks\": {\n    \"PreToolUse\": [\n      {\n        \"matcher\": \"Bash\",\n        \"hooks\": [\n          {\n            \"type\": \"command\",\n            \"command\": \"my-check\"\n          }\n        ]\n      }\n    ]\n  }\n}\n";
    fs::write(&settings, mine).unwrap(); // allow-direct-write
    let codex = home.path().join(".codex/config.toml");
    fs::create_dir_all(codex.parent().unwrap()).unwrap();
    fs::write(&codex, "# mine\nmodel = \"o3\"\n").unwrap(); // allow-direct-write
    let guard = |id: &str| install::guarded(home.path(), id);

    assert_eq!(
        (guard("claude"), guard("codex"), guard("cursor")),
        (Some(false), Some(false), None)
    );
    install::connect(home.path(), &exe, "claude", true).unwrap();
    install::connect(home.path(), &exe, "codex", true).unwrap();
    assert_eq!((guard("claude"), guard("codex")), (Some(true), Some(true)));
    let v: Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    let ours = format!("\"{}\" guard claude", exe.display());
    for event in ["PreToolUse", "PostToolUse"] {
        let last = v["hooks"][event]
            .as_array()
            .unwrap()
            .last()
            .unwrap()
            .clone();
        assert_eq!(last["hooks"][0]["command"], json!(ours), "{event}");
        assert_eq!(last["matcher"], "Edit|Write|MultiEdit|NotebookEdit|Bash");
    }
    assert_eq!(
        v["hooks"]["PreToolUse"][0]["hooks"][0]["command"],
        "my-check"
    );
    let toml = fs::read_to_string(&codex).unwrap();
    assert!(toml.starts_with("# mine\nmodel = \"o3\"\n"), "{toml}");
    let doc: toml::Value = toml::from_str(&toml).unwrap();
    let hook = &doc["hooks"]["PreToolUse"][0];
    assert_eq!(hook["matcher"].as_str(), Some("^(Bash|apply_patch)$"));
    assert_eq!(
        hook["hooks"][0]["command"].as_str(),
        Some(format!("\"{}\" guard codex", exe.display()).as_str())
    );
    // Turning it on twice keeps one.
    install::set_guard(home.path(), &exe, "claude", true).unwrap();
    let v: Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    assert_eq!(v["hooks"]["PreToolUse"].as_array().unwrap().len(), 2);

    // The switch off, then on, then disconnecting: my settings are back as they were.
    install::set_guard(home.path(), &exe, "claude", false).unwrap();
    assert_eq!(guard("claude"), Some(false));
    assert_eq!(fs::read_to_string(&settings).unwrap(), mine);
    install::set_guard(home.path(), &exe, "claude", true).unwrap();
    install::connect(home.path(), &exe, "claude", false).unwrap();
    install::connect(home.path(), &exe, "codex", false).unwrap();
    assert_eq!(fs::read_to_string(&settings).unwrap(), mine);
    assert_eq!(
        fs::read_to_string(&codex).unwrap(),
        "# mine\nmodel = \"o3\"\n"
    );

    // Codex with a hooks.json: the hook goes there, not in config.toml.
    let json_hooks = home.path().join(".codex/hooks.json");
    fs::write(&json_hooks, "{}\n").unwrap(); // allow-direct-write
    install::connect(home.path(), &exe, "codex", true).unwrap();
    assert_eq!(guard("codex"), Some(true));
    assert!(
        fs::read_to_string(&json_hooks)
            .unwrap()
            .contains("guard codex")
    );
    assert!(!fs::read_to_string(&codex).unwrap().contains("guard"));
    // An agent never connected gets no settings file from disconnecting.
    let empty = tempfile::tempdir().unwrap();
    install::connect(empty.path(), &exe, "claude", false).unwrap();
    assert!(!empty.path().join(".claude").exists());
}

// scenario: AGENT-07
#[test]
fn a_vault_agents_may_edit_files_in_also_takes_drafts() {
    let (dir, _vault) = sample();
    let cfg = tempfile::tempdir().unwrap();
    config(cfg.path(), dir.path(), true, "files");
    let (code, out) = cli(
        &[
            "create-draft",
            "--json",
            r#"{"client":"example-tech","lines":[{"description":"Review","amount":5000}]}"#,
        ],
        cfg.path(),
    );
    assert_eq!(code, 0, "{out}");
    let (code, out) = cli(&["status"], cfg.path());
    assert_eq!(code, 0);
    assert!(out.contains("read, prepare drafts and edit files"), "{out}");
}

// scenario: AGENT-05
#[test]
fn agents_are_told_to_use_the_tools_and_not_edit_vault_files() {
    let cfg = tempfile::tempdir().unwrap();
    let init = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}});
    let reply = mcp::answer(&init, cfg.path(), None, NOW, day("2026-12-09")).unwrap();
    let text = reply["result"]["instructions"].as_str().unwrap();
    assert_eq!(text, mcp::INSTRUCTIONS);
    for said in [
        "Never edit",
        "ask",
        "skips the app's checks",
        "create_draft",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
}

mod import {
    use super::*;
    use crate::config::HistoryConfig;

    const CSV: &str = "Client,Invoice,Price,Currency,Issue Date,Paid,Description\n\
        EXAMPLE TECHNOLOGIES LTD,,1200.50,EUR,2026-10-01,2026-10-20,October\n\
        example-tech,,300,EUR,2026-11-01,,November\n\
        Nobody Ltd,,10,EUR,2026-11-02,,Lost\n";

    /// Agents on for `vault` with `access`, its history kept on this computer.
    fn setup(
        access: &str,
    ) -> (
        tempfile::TempDir,
        Vault,
        tempfile::TempDir,
        Box<dyn crate::history::History>,
    ) {
        let (dir, vault) = sample();
        let cfg = tempfile::tempdir().unwrap();
        config(cfg.path(), dir.path(), true, access);
        let mut c = load_config(cfg.path());
        c.history = vec![HistoryConfig {
            path: dir.path().display().to_string(),
            ..Default::default()
        }];
        ConfigStore::new(cfg.path()).save(&c).unwrap();
        let git = crate::wiring::history(cfg.path(), dir.path());
        crate::history::start(git.as_ref(), NOW).unwrap();
        (dir, vault, cfg, git)
    }

    fn tool(cfg: &Path, name: &str, args: Value) -> (bool, String) {
        let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args } });
        let r = mcp::answer(&call, cfg, None, NOW, day("2026-12-09")).unwrap();
        let text = r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_owned();
        (!r["result"]["isError"].as_bool().unwrap(), text)
    }

    fn invoices(vault: &Vault) -> usize {
        invoices::list(vault, day("2026-12-09")).unwrap().len()
    }

    // scenario: IMP-07
    #[test]
    fn an_agent_is_told_how_to_import_and_checks_without_changing_anything() {
        let (_dir, vault, cfg, git) = setup("read");
        let (ok, guide) = tool(cfg.path(), "import_guide", json!({}));
        assert!(ok);
        for want in ["| Client |", "check_import", "Reconcile", "Ask the user"] {
            assert!(guide.contains(want), "{want} in the guide");
        }
        let before = invoices(&vault);
        let (ok, text) = tool(cfg.path(), "check_import", json!({ "csv": CSV }));
        assert!(ok, "{text}");
        let v: Value = serde_json::from_str(&text).unwrap();
        let s = &v["summary"];
        assert_eq!(s["rows"], 3);
        assert_eq!(s["invoices"], 2);
        assert_eq!(s["paid"], 1);
        assert_eq!(
            s["totals"],
            json!([{ "currency": "EUR", "total": "1500.50", "invoices": 2 }])
        );
        assert_eq!(s["numbers"], json!(["AS-38/2026", "AS-39/2026"]));
        assert_eq!(s["left_out"][0]["line"], 4);
        assert!(
            s["left_out"][0]["problem"]
                .as_str()
                .unwrap()
                .contains("Nobody Ltd")
        );
        assert_eq!(invoices(&vault), before, "a check changes nothing");
        assert_eq!(git.log(10).unwrap().len(), 1, "no step recorded");

        // From a file too, named by it.
        let file = cfg.path().join("Old app export.csv");
        fs::write(&file, CSV).unwrap(); // allow-direct-write
        let (ok, _) = tool(
            cfg.path(),
            "check_import",
            json!({ "file": file.display().to_string() }),
        );
        assert!(ok);
    }

    // scenario: IMP-08
    #[test]
    fn an_agent_imports_only_where_files_may_be_edited_and_each_step_is_in_the_history() {
        let (dir, vault, cfg, git) = setup("drafts");
        let before = invoices(&vault);
        let (ok, text) = tool(cfg.path(), "import_invoices", json!({ "csv": CSV }));
        assert!(
            !ok && text.contains("Read, drafts and edit files"),
            "{text}"
        );
        assert_eq!(invoices(&vault), before);

        // A client may be added where drafts are allowed: one step.
        let (ok, text) = tool(
            cfg.path(),
            "create_client",
            json!({ "name": "Nobody Ltd", "country": "gb", "currency": "eur", "email": ["a@example.com"], "prefix": "nb" }),
        );
        assert!(ok, "{text}");
        let saved = fs::read_to_string(dir.path().join("clients/nobody-ltd.toml")).unwrap();
        assert!(
            saved.contains("country = \"GB\"") && saved.contains("a@example.com"),
            "{saved}"
        );
        let (ok, text) = tool(cfg.path(), "create_client", json!({ "name": "nobody ltd" }));
        assert!(!ok && text.contains("already"), "{text}");

        config(cfg.path(), dir.path(), true, "files");
        let mut c = load_config(cfg.path());
        c.history = vec![HistoryConfig {
            path: dir.path().display().to_string(),
            ..Default::default()
        }];
        ConfigStore::new(cfg.path()).save(&c).unwrap();
        let (ok, text) = tool(
            cfg.path(),
            "import_invoices",
            json!({ "csv": CSV, "source": "Invoices 2026.xlsx" }),
        );
        assert!(ok, "{text}");
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["summary"]["invoices"], 3);
        assert_eq!(invoices(&vault), before + 3);

        let log = git.log(10).unwrap();
        let messages: Vec<&str> = log.iter().map(|c| c.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "Agent: Imported 3 invoices from Invoices 2026.xlsx",
                "Agent: Added client nobody-ltd",
                "History started"
            ]
        );
        assert_eq!(log[0].files.len(), 3, "{:?}", log[0].files);

        // Again: every number is there already, nothing comes in, no step.
        let (ok, text) = tool(cfg.path(), "import_invoices", json!({ "csv": CSV }));
        assert!(ok, "{text}");
        assert_eq!(git.log(10).unwrap().len(), 3);
    }
}

/// A standalone `duly` in `dir` that answers `--version` like the real one.
#[cfg(unix)]
fn standalone_duly(dir: &Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(dir).unwrap();
    let path = dir.join("duly");
    fs::write(&path, "#!/bin/sh\necho 'duly 9.9.9'\n").unwrap(); // allow-direct-write
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

// scenario: AGENT-11
#[cfg(unix)]
#[test]
fn a_standalone_duly_is_shown_and_never_installed_over() {
    let home = tempfile::tempdir().unwrap();
    let exe = home.path().join("Duly.app/Contents/MacOS/Duly");
    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, "").unwrap(); // allow-direct-write
    let none: Option<std::ffi::OsString> = None;
    assert_eq!(
        install::command_state_in(home.path(), &exe, none.clone()).state,
        "missing"
    );

    // Installed elsewhere on the PATH (a Homebrew link, say): found, with its version.
    let brew = home.path().join("brew/bin");
    let found = standalone_duly(&brew);
    let path = Some(std::env::join_paths([&brew]).unwrap());
    let s = install::command_state_in(home.path(), &exe, path.clone());
    assert_eq!(
        (s.state.as_str(), s.path.as_str(), s.version.as_str()),
        ("standalone", found.display().to_string().as_str(), "9.9.9")
    );

    // Installed by its script into ~/.local/bin: the same; the app never replaces it.
    fs::remove_file(&found).unwrap();
    let local = standalone_duly(&install::bin_dir(home.path()));
    let s = install::command_state_in(home.path(), &exe, none);
    assert_eq!(
        (s.state.as_str(), s.version.as_str()),
        ("standalone", "9.9.9")
    );
    assert!(install::install_command_in(home.path(), &exe, None).is_err());
    assert!(install::remove_command_in(home.path(), &exe, None).is_ok());
    assert!(local.exists(), "never removed either");
}

// scenario: AGENT-11
#[cfg(unix)]
#[test]
fn a_duly_that_never_answers_doesnt_hold_the_app_up() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().unwrap();
    let exe = home.path().join("Duly.app/Contents/MacOS/Duly");
    let dir = home.path().join("bin");
    fs::create_dir_all(&dir).unwrap();
    let stuck = dir.join("duly");
    fs::write(&stuck, "#!/bin/sh\nsleep 30\n").unwrap(); // allow-direct-write
    fs::set_permissions(&stuck, fs::Permissions::from_mode(0o755)).unwrap();
    let started = std::time::Instant::now();
    let s = install::command_state_in(
        home.path(),
        &exe,
        Some(std::env::join_paths([&dir]).unwrap()),
    );
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
    assert_eq!((s.state.as_str(), s.version.as_str()), ("standalone", ""));
}

// scenario: AGENT-12
#[test]
fn an_agent_reads_the_reports_with_read_only_access() {
    let (dir, vault) = sample();
    let cfg = tempfile::tempdir().unwrap();
    config(cfg.path(), dir.path(), true, "read");
    let before = invoices::list(&vault, day("2026-12-09")).unwrap();
    let (code, out) = cli(&["report", "--kind", "income"], cfg.path());
    assert_eq!(code, 0, "{out}");
    let r: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        r["by_month"].as_array().map(Vec::len),
        Some(0),
        "nothing sent yet: {out}"
    );
    let (code, out) = cli(
        &["report", "--kind", "unpaid", "--format", "csv"],
        cfg.path(),
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("client,currency,Not due yet,"), "{out}");
    let (code, out) = cli(
        &[
            "report",
            "--kind",
            "tax",
            "--from",
            "2026-01-01",
            "--to",
            "2026-03-31",
        ],
        cfg.path(),
    );
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        serde_json::from_str::<Value>(&out).unwrap()["rows"],
        json!([])
    );
    let (code, _) = cli(&["report", "--kind", "profit"], cfg.path());
    assert_ne!(code, 0, "no such report");
    assert_eq!(invoices::list(&vault, day("2026-12-09")).unwrap(), before);
}
