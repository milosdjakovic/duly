//! The core and the `duly` command must build without Tauri, so a server and a standalone `duly`
//! can use them (decision 0031, docs/architecture/platforms.md). Only `src-tauri` may depend on it.

use std::path::Path;

#[test]
fn the_core_and_the_command_dont_depend_on_tauri() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for name in ["core", "cli"] {
        let manifest = std::fs::read_to_string(crates.join(name).join("Cargo.toml")).unwrap();
        let deps: Vec<&str> = manifest
            .lines()
            .filter(|l| l.trim_start().starts_with("tauri"))
            .collect();
        assert!(
            deps.is_empty(),
            "crates/{name} depends on Tauri (only src-tauri may, docs/architecture/platforms.md): {deps:?}"
        );
    }
}
