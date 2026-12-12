//! The core must build without Tauri, so a vault server can use it later (decision 0031,
//! docs/architecture/platforms.md). Only the desktop shell modules may name Tauri.

use std::path::Path;

const SHELL: &[&str] = &[
    "lib.rs",
    "main.rs",
    "commands.rs",
    "events.rs",
    "window.rs",
    "menu.rs",
    "drive.rs",
    "boundary_tests.rs",
];

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn only_the_desktop_shell_uses_tauri() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    let mut offenders = Vec::new();
    for file in files {
        let relative = file
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if SHELL.contains(&relative.as_str()) {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        if ["tauri::", "tauri_specta", "tauri_plugin", "use tauri"]
            .iter()
            .any(|word| text.contains(word))
        {
            offenders.push(relative);
        }
    }
    assert!(
        offenders.is_empty(),
        "Tauri used outside the desktop shell (keep the core free of it, docs/architecture/platforms.md): {offenders:?}"
    );
}
