//! The core and the `duly` command must build without Tauri, so a server and a standalone `duly`
//! can use them (decision 0031, docs/architecture/platforms.md). Only `src-tauri` may depend on it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Every crate `root` pulls in, directly or through others, as resolved in `Cargo.lock`.
fn reached(lock: &toml::Table, root: &str) -> BTreeSet<String> {
    let mut deps: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for package in lock["package"].as_array().unwrap() {
        let name = package["name"].as_str().unwrap().to_string();
        let list = package.get("dependencies").and_then(|d| d.as_array());
        let names = list.into_iter().flatten().filter_map(|d| d.as_str());
        // An entry reads "name" or "name version (source)".
        let names = names.map(|d| d.split(' ').next().unwrap_or(d).to_string());
        deps.entry(name).or_default().extend(names);
    }
    let mut seen = BTreeSet::new();
    let mut todo = vec![root.to_string()];
    while let Some(name) = todo.pop() {
        if seen.insert(name.clone()) {
            todo.extend(deps.get(&name).cloned().unwrap_or_default());
        }
    }
    seen
}

#[test]
fn the_core_and_the_command_dont_depend_on_tauri() {
    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    let lock: toml::Table = toml::from_str(&std::fs::read_to_string(lock).unwrap()).unwrap();
    for root in ["duly-core", "duly-cli"] {
        let all = reached(&lock, root);
        assert!(all.len() > 10, "{root} not found in Cargo.lock");
        let tauri: Vec<&String> = all.iter().filter(|n| n.starts_with("tauri")).collect();
        assert!(
            tauri.is_empty(),
            "{root} depends on Tauri (only src-tauri may, docs/architecture/platforms.md): {tauri:?}"
        );
    }
}
