//! The `duly` command's adapters, built in this one place (decision 0032): the core sees only its
//! ports. The desktop app wires its own (`src-tauri/src/wiring.rs`).

use std::path::Path;

use duly_core::ports::History;

/// A vault's history: git, outside the vault, in this computer's app data folder `config_dir`.
pub fn history(config_dir: &Path, vault: &Path) -> Box<dyn History> {
    Box::new(duly_core::history::git::GitHistory::new(config_dir, vault))
}
