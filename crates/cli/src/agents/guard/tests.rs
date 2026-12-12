use super::*;
use std::fs;

const NOW: &str = "2026-12-10T10:00:00+01:00";

/// A config folder knowing two vaults: `main` (open, drafts) and `free` (agents edit files).
fn setup() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("config");
    let main = dir.path().join("Invoices");
    let free = dir.path().join("Free");
    fs::create_dir_all(main.join("clients")).unwrap();
    fs::create_dir_all(&free).unwrap();
    fs::create_dir_all(&config).unwrap();
    fs::write(
        config.join("config.toml"),
        format!(
            "current_vault = {main:?}\n\n[[recent]]\npath = {main:?}\nname = \"My invoices\"\n\n\
             [agents]\nenabled = true\n\n[[agents.vaults]]\npath = {main:?}\naccess = \"drafts\"\n\n\
             [[agents.vaults]]\npath = {free:?}\naccess = \"files\"\n",
            main = main.display().to_string(),
            free = free.display().to_string(),
        ),
    ) // allow-direct-write
    .unwrap();
    (dir, config, main, free)
}

fn claude(event: &str, session: &str, tool: &str, input: Value, cwd: &Path) -> String {
    json!({
        "hook_event_name": event, "session_id": session, "tool_name": tool,
        "tool_input": input, "cwd": cwd.display().to_string(),
    })
    .to_string()
}

fn decision(out: &Option<String>) -> Option<String> {
    let v: Value = serde_json::from_str(out.as_deref()?).ok()?;
    v["hookSpecificOutput"]["permissionDecision"]
        .as_str()
        .map(str::to_owned)
}

#[test]
fn edits_patches_and_commands_are_read_from_both_agents_inputs() {
    let cwd = Path::new("/work/here");
    let w = writes(&json!({"tool_name": "Edit", "cwd": "/work/here",
        "tool_input": {"file_path": "../v/clients/a.toml"}}));
    assert_eq!(w.files, vec![PathBuf::from("/work/v/clients/a.toml")]);
    let w = writes(&json!({"tool_name": "NotebookEdit", "cwd": "/work/here",
        "tool_input": {"notebook_path": "/n.ipynb"}}));
    assert_eq!(w.files, vec![PathBuf::from("/n.ipynb")]);
    let patch = "*** Begin Patch\n*** Update File: clients/a.toml\n@@\n-x\n+y\n*** Add File: /abs/b.toml\n\
                 +z\n*** Delete File: c.toml\n*** Update File: d.toml\n*** Move to: e.toml\n*** End Patch";
    let w = writes(&json!({"tool_name": "apply_patch", "cwd": "/work/here",
        "tool_input": {"command": patch}}));
    assert_eq!(
        w.files,
        [
            "clients/a.toml",
            "/abs/b.toml",
            "c.toml",
            "d.toml",
            "e.toml"
        ]
        .iter()
        .map(|p| normal(Path::new(p), cwd))
        .collect::<Vec<_>>()
    );
    let w = writes(&json!({"tool_name": "Bash", "cwd": "/w", "tool_input": {"command": "rm x"}}));
    assert_eq!((w.shell.as_deref(), w.files.len()), (Some("rm x"), 0));
    let w = writes(&json!({"tool_name": "Bash", "tool_input": {"command": ["rm", "x"]}}));
    assert_eq!(w.shell.as_deref(), Some("rm x"));
    let w = writes(&json!({"tool_name": "Read", "tool_input": {"file_path": "/v/a"}}));
    assert_eq!(
        w,
        Writes {
            cwd: "/".into(),
            ..Writes::default()
        }
    );
}

#[test]
fn plainly_reading_commands_dont_count_as_writing() {
    for c in [
        "cat clients/a.toml",
        "ls -la && grep -r acme . | head -5",
        "LANG=C sort a.toml | uniq",
        "sed -n 1,5p a.toml",
        "find . -name '*.toml'",
        "git log --oneline; git status",
        "ls 2>/dev/null",
        "/bin/cat a",
    ] {
        assert!(reads_only(c), "{c}");
    }
    for c in [
        "echo x > a.toml",
        "cat a >> b",
        "sed -i '' s/a/b/ a.toml",
        "sed --in-place s/a/b/ a.toml",
        "find . -delete",
        "find . -exec rm {} ;",
        "git commit -am x",
        "git",
        "rm a.toml",
        "cat a | tee b",
        "cp a b",
        "cat $(ls)",
        "cat `ls`",
        "python3 fix.py",
    ] {
        assert!(!reads_only(c), "{c}");
    }
}

#[test]
fn a_write_counts_only_inside_a_known_vault() {
    let (_d, config, main, _free) = setup();
    let vaults = vaults(&load_config(&config));
    assert_eq!(vaults.len(), 2);
    assert_eq!(vaults[0].name, "My invoices");
    assert_eq!(vaults[1].name, "Free");
    let at = |files: Vec<PathBuf>, shell: Option<&str>, cwd: &Path| {
        hit(
            &vaults,
            &Writes {
                files,
                shell: shell.map(str::to_owned),
                cwd: cwd.to_path_buf(),
            },
        )
        .map(|g| g.name.clone())
    };
    let elsewhere = main.parent().unwrap().join("Elsewhere");
    let mine = Some("My invoices".to_owned());
    assert_eq!(
        at(vec![main.join("clients/new.toml")], None, &elsewhere),
        mine
    );
    assert_eq!(
        at(vec![main.join("../Elsewhere/a.toml")], None, &elsewhere),
        None
    );
    assert_eq!(at(vec![elsewhere.join("a.toml")], None, &elsewhere), None);
    let rm = format!("rm {}/clients/a.toml", main.display());
    assert_eq!(at(vec![], Some(&rm), &elsewhere), mine);
    assert_eq!(at(vec![], Some("rm clients/a.toml"), &main), mine);
    assert_eq!(at(vec![], Some("rm a.toml"), &elsewhere), None);
    let cat = format!("cat {}/clients/a.toml", main.display());
    assert_eq!(at(vec![], Some(&cat), &elsewhere), None);
    // The same folder through a link (on macOS /var is /private/var).
    let real = main.canonicalize().unwrap();
    assert_eq!(at(vec![real.join("a.toml")], None, &elsewhere), mine);
}

// scenario: AGENT-06
#[test]
fn claude_code_is_asked_once_per_session_and_vault_then_works() {
    let (_d, config, main, _free) = setup();
    let edit = |event: &str, session: &str, file: PathBuf| {
        answer(
            "claude",
            &claude(event, session, "Write", json!({"file_path": file}), &main),
            &config,
            NOW,
        )
    };
    let file = main.join("clients/new.toml");
    let first = edit("PreToolUse", "s1", file.clone());
    assert_eq!(decision(&first).as_deref(), Some("ask"));
    assert!(first.unwrap().contains("My invoices"));
    // Not allowed yet (refused, so no PostToolUse): asked again.
    assert_eq!(
        decision(&edit("PreToolUse", "s1", file.clone())).as_deref(),
        Some("ask")
    );
    assert!(super::super::recent(&config, 10).is_empty());
    // Allowed: the tool ran, so PostToolUse comes; from then on this session isn't asked.
    assert_eq!(edit("PostToolUse", "s1", file.clone()), None);
    assert_eq!(edit("PreToolUse", "s1", main.join("vault.toml")), None);
    assert_eq!(edit("PostToolUse", "s1", file.clone()), None);
    let log = super::super::recent(&config, 10);
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(
        log[0].summary,
        "You allowed Claude Code: edited clients/new.toml"
    );
    // Another session is asked again.
    assert_eq!(
        decision(&edit("PreToolUse", "s2", file)).as_deref(),
        Some("ask")
    );
    // Reading, and a folder that isn't a vault, aren't asked about.
    let read = claude(
        "PreToolUse",
        "s3",
        "Read",
        json!({"file_path": main.join("a")}),
        &main,
    );
    assert_eq!(answer("claude", &read, &config, NOW), None);
    let other = main.parent().unwrap().join("notes.md");
    assert_eq!(edit("PreToolUse", "s3", other), None);
    let ls = claude(
        "PreToolUse",
        "s3",
        "Bash",
        json!({"command": "ls clients"}),
        &main,
    );
    assert_eq!(answer("claude", &ls, &config, NOW), None);
    let rm = claude(
        "PreToolUse",
        "s3",
        "Bash",
        json!({"command": "rm clients/a.toml"}),
        &main,
    );
    assert_eq!(
        decision(&answer("claude", &rm, &config, NOW)).as_deref(),
        Some("ask")
    );
}

// scenario: AGENT-06
#[test]
fn codex_is_refused_once_with_a_message_then_goes_through() {
    let (_d, config, main, _free) = setup();
    let patch = |session: &str| {
        let input = json!({
            "hook_event_name": "PreToolUse", "session_id": session, "tool_name": "apply_patch",
            "cwd": main.display().to_string(),
            "tool_input": {"command": "*** Begin Patch\n*** Update File: vault.toml\n*** End Patch"},
        });
        answer("codex", &input.to_string(), &config, NOW)
    };
    let first = patch("c1");
    assert_eq!(decision(&first).as_deref(), Some("deny"));
    assert!(first.unwrap().contains("ask them in chat first"));
    assert_eq!(patch("c1"), None);
    assert_eq!(patch("c1"), None);
    assert_eq!(super::super::recent(&config, 10).len(), 1);
    assert_eq!(decision(&patch("c2")).as_deref(), Some("deny"));
}

// scenario: AGENT-07
#[test]
fn a_vault_set_to_edit_files_is_never_asked_about() {
    let (_d, config, _main, free) = setup();
    let input = claude(
        "PreToolUse",
        "s1",
        "Edit",
        json!({"file_path": free.join("a.toml")}),
        &free,
    );
    assert_eq!(answer("claude", &input, &config, NOW), None);
    let codex = json!({"hook_event_name": "PreToolUse", "session_id": "c", "tool_name": "Bash",
        "cwd": free.display().to_string(), "tool_input": {"command": "rm a.toml"}});
    assert_eq!(answer("codex", &codex.to_string(), &config, NOW), None);
}

#[test]
fn input_it_cant_read_lets_the_call_through() {
    let (_d, config, main, _free) = setup();
    assert_eq!(answer("claude", "not json", &config, NOW), None);
    assert_eq!(answer("claude", "{}", &config, NOW), None);
    let no_session = json!({"hook_event_name": "PreToolUse", "tool_name": "Write",
        "tool_input": {"file_path": main.join("a.toml")}});
    // Without a session id it still asks, every time.
    assert_eq!(
        decision(&answer("claude", &no_session.to_string(), &config, NOW)).as_deref(),
        Some("ask")
    );
    let other = claude(
        "PreToolUse",
        "s",
        "Write",
        json!({"file_path": main.join("a")}),
        &main,
    );
    assert_eq!(answer("cursor", &other, &config, NOW), None);
}
