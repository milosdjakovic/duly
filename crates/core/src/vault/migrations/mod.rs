//! `format_version` handling and format migrations.
//!
//! The vault format has one version number for all record types. A file without
//! `format_version` is treated as version 1. Files are migrated in memory when read and written
//! back in the new format only when Duly saves them.
//!
//! Adding version N+1: write `vN_to_vN+1.rs` with a pure function on the document, append it to
//! [`MIGRATIONS`], keep the old fixture vault and add `fixtures/vaults/vN+1-sample/`.

use toml_edit::{DocumentMut, Table, value};

use super::{Result, VaultError, VaultPath};

mod v1_to_v2;
mod v2_to_v3;
mod v3_to_v4;
mod v4_to_v5;
mod v5_to_v6;
mod v6_to_v7;
mod v7_to_v8;
mod v8_to_v9;

/// One migration step: upgrades a document of the given record kind by one version.
type Migration = fn(kind: &str, doc: &mut DocumentMut) -> std::result::Result<(), String>;

/// `MIGRATIONS[i]` upgrades version `i + 1` to `i + 2`.
const MIGRATIONS: &[Migration] = &[
    v1_to_v2::migrate,
    v2_to_v3::migrate,
    v3_to_v4::migrate,
    v4_to_v5::migrate,
    v5_to_v6::migrate,
    v6_to_v7::migrate,
    v7_to_v8::migrate,
    v8_to_v9::migrate,
];

/// The format version this build reads and writes.
pub const CURRENT: u32 = MIGRATIONS.len() as u32 + 1;

/// The file's format version.
pub fn version_of(path: &VaultPath, doc: &DocumentMut) -> Result<u32> {
    match doc.get("format_version") {
        None => Ok(1),
        Some(item) => item
            .as_integer()
            .and_then(|v| u32::try_from(v).ok())
            .filter(|v| *v >= 1)
            .ok_or_else(|| VaultError::Invalid {
                path: path.to_string(),
                message: "format_version must be a whole number of 1 or more".into(),
            }),
    }
}

/// Brings a document to [`CURRENT`]. Refuses files from a newer Duly.
pub fn upgrade(kind: &str, path: &VaultPath, doc: &mut DocumentMut) -> Result<()> {
    let from = version_of(path, doc)?;
    if from > CURRENT {
        return Err(VaultError::TooNew {
            path: path.to_string(),
            found: from,
            supported: CURRENT,
        });
    }
    for step in &MIGRATIONS[(from - 1) as usize..] {
        step(kind, doc).map_err(|message| VaultError::Invalid {
            path: path.to_string(),
            message: format!("migration failed: {message}"),
        })?;
    }
    if from < CURRENT {
        set_version(doc);
    }
    Ok(())
}

/// Sets `format_version = CURRENT`, as the first key if it has to be added.
pub fn set_version(doc: &mut DocumentMut) {
    let version = i64::from(CURRENT);
    if let Some(item) = doc.get_mut("format_version") {
        if item.as_integer() != Some(version) {
            let decor = item.as_value().map(|v| v.decor().clone());
            *item = value(version);
            if let (Some(decor), Some(v)) = (decor, item.as_value_mut()) {
                *v.decor_mut() = decor;
            }
        }
        return;
    }
    let root = doc.as_table_mut();
    let mut rebuilt = Table::new();
    *rebuilt.decor_mut() = root.decor().clone();
    rebuilt.insert("format_version", value(version));
    let mut first = true;
    for (name, item) in root.iter() {
        let Some(key) = root.key(name) else { continue };
        let mut key = key.clone();
        // A comment at the top of the file belongs to the first key: keep it at the top.
        if first
            && !item.is_table()
            && !item.is_array_of_tables()
            && let (Some(prefix), Some(mut fv)) = (
                key.leaf_decor().prefix().cloned(),
                rebuilt.key_mut("format_version"),
            )
        {
            fv.leaf_decor_mut().set_prefix(prefix);
            key.leaf_decor_mut().set_prefix("");
        }
        first = false;
        rebuilt.insert_formatted(&key, item.clone());
    }
    *root = rebuilt;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(s: &str) -> DocumentMut {
        s.parse().unwrap()
    }

    fn path() -> VaultPath {
        VaultPath::new("vault.toml").unwrap()
    }

    #[test]
    fn missing_version_is_one() {
        assert_eq!(version_of(&path(), &doc("name = \"x\"")).unwrap(), 1);
    }

    #[test]
    fn bad_version_is_an_error() {
        for bad in [
            "format_version = 0",
            "format_version = \"1\"",
            "format_version = -2",
        ] {
            assert!(version_of(&path(), &doc(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn newer_version_is_refused() {
        let mut d = doc(&format!("format_version = {}\n", CURRENT + 1));
        assert!(matches!(
            upgrade("vault", &path(), &mut d),
            Err(VaultError::TooNew { .. })
        ));
    }

    #[test]
    fn set_version_goes_first_and_keeps_top_comment() {
        let mut d = doc("# My vault\nname = \"x\"\n\n[terms]\ndays = 14\n");
        set_version(&mut d);
        assert_eq!(
            d.to_string(),
            format!("# My vault\nformat_version = {CURRENT}\nname = \"x\"\n\n[terms]\ndays = 14\n")
        );
    }

    #[test]
    fn current_matches_migration_count() {
        assert_eq!(CURRENT as usize, MIGRATIONS.len() + 1);
    }
}
