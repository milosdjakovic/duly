//! The vault: the user's data folder. See docs/architecture/storage.md and docs/vault-format/.
//!
//! Layers:
//! - [`VaultStore`]: text files by vault-relative path (read, atomic write, list, trash).
//!   [`FileVault`] is the folder implementation; later backends store the same text.
//! - [`Vault`]: typed records on top of any store. Handles `format_version`, migrations and
//!   merging into the existing document so unknown keys and comments survive.

mod error;
mod file;
mod merge;
pub mod migrations;
mod path;
mod store;

pub use error::VaultError;
pub use file::FileVault;
pub use file::atomic_write;
pub(crate) use file::keep_aside;
pub use path::{VaultPath, validate_slug};
pub use store::{Entry, EntryKind, VaultStore};

use serde::{Serialize, de::DeserializeOwned};
use toml_edit::DocumentMut;

pub type Result<T> = std::result::Result<T, VaultError>;

/// A record type stored as one TOML file.
pub trait Record: Serialize + DeserializeOwned {
    /// Short name of the record type, e.g. "client". Used by migrations and in messages.
    const KIND: &'static str;
}

/// What a save did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    Written,
    /// The file already had exactly this content; nothing was written.
    Unchanged,
}

/// Typed access to records in a store.
pub struct Vault {
    store: Box<dyn VaultStore>,
    /// Serializes read-merge-write cycles within this app, so two saves can't interleave.
    save_lock: std::sync::Mutex<()>,
}

impl Vault {
    pub fn new(store: impl VaultStore + 'static) -> Self {
        Self {
            store: Box::new(store),
            save_lock: std::sync::Mutex::new(()),
        }
    }

    pub fn store(&self) -> &dyn VaultStore {
        self.store.as_ref()
    }

    /// Reads a record. `None` if the file doesn't exist. Older formats are migrated in memory.
    pub fn load<T: Record>(&self, path: &VaultPath) -> Result<Option<T>> {
        Ok(self.load_with_text(path)?.map(|(record, _)| record))
    }

    /// [`Self::load`], plus the exact text it was read from (for detecting later changes).
    pub fn load_with_text<T: Record>(&self, path: &VaultPath) -> Result<Option<(T, String)>> {
        let Some(text) = self.store.read(path)? else {
            return Ok(None);
        };
        let doc = self.parse_current::<T>(path, &text)?;
        Ok(Some((decode(path, &doc)?, text)))
    }

    /// Writes a record, merging it into the existing file: keys Duly doesn't know, comments and
    /// key order are kept; known keys that are now empty are removed. Writes nothing if the
    /// result equals the file. `format_version` is added to new files and migrated ones only.
    pub fn save<T: Record>(&self, path: &VaultPath, record: &T) -> Result<Saved> {
        // A poisoned lock only means another save panicked; the files are still consistent.
        let _guard = self.save_lock.lock().unwrap_or_else(|e| e.into_inner());
        let current = self.store.read(path)?;
        let new = encode(path, record)?;

        let doc = match &current {
            Some(text) => {
                let doc = self.parse_current::<T>(path, text)?;
                // What Duly understood from the file: anything else in it is unknown and kept.
                let known = encode(path, &decode::<T>(path, &doc)?)?;
                let mut doc = doc;
                let had_version = doc.contains_key("format_version");
                merge::merge(doc.as_table_mut(), Some(known.as_table()), new.as_table());
                // A record type with `extra` reads `format_version` as one of its extras; a
                // record built without them must not remove it. A file without one stays so.
                if had_version && !doc.contains_key("format_version") {
                    migrations::set_version(&mut doc);
                }
                doc
            }
            None => {
                let mut doc = DocumentMut::new();
                migrations::set_version(&mut doc);
                merge::merge(doc.as_table_mut(), None, new.as_table());
                space_first_table(&mut doc);
                doc
            }
        };

        let text = doc.to_string();
        if current.as_deref() == Some(text.as_str()) {
            return Ok(Saved::Unchanged);
        }
        self.store.write(path, &text)?;
        Ok(Saved::Written)
    }

    /// Moves a record file to the vault's trash.
    pub fn delete(&self, path: &VaultPath) -> Result<()> {
        self.store.trash(path)
    }

    fn parse_current<T: Record>(&self, path: &VaultPath, text: &str) -> Result<DocumentMut> {
        let mut doc = parse(path, text)?;
        migrations::upgrade(T::KIND, path, &mut doc)?;
        Ok(doc)
    }
}

pub(crate) fn parse(path: &VaultPath, text: &str) -> Result<DocumentMut> {
    text.parse::<DocumentMut>().map_err(|e| VaultError::Parse {
        path: path.to_string(),
        message: e.to_string(),
    })
}

fn decode<T: Record>(path: &VaultPath, doc: &DocumentMut) -> Result<T> {
    toml::from_str(&doc.to_string()).map_err(|e| VaultError::Invalid {
        path: path.to_string(),
        message: e.to_string(),
    })
}

fn encode<T: Record>(path: &VaultPath, record: &T) -> Result<DocumentMut> {
    let text = toml::to_string(record).map_err(|e| VaultError::Invalid {
        path: path.to_string(),
        message: e.to_string(),
    })?;
    let mut doc = parse(path, &text)?;
    inline_short_lists(doc.as_table_mut());
    Ok(doc)
}

/// A new file whose record starts with a table (`[[services]]`) gets a blank line between
/// `format_version` and it, as tables after plain keys have everywhere else.
fn space_first_table(doc: &mut DocumentMut) {
    use toml_edit::Item;
    let Some((_, item)) = doc.as_table_mut().iter_mut().find(|(_, i)| !i.is_value()) else {
        return;
    };
    let decor = match item {
        Item::Table(t) => Some(t.decor_mut()),
        Item::ArrayOfTables(a) => a.iter_mut().next().map(|t| t.decor_mut()),
        _ => None,
    };
    if let Some(decor) = decor
        && decor
            .prefix()
            .and_then(|p| p.as_str())
            .is_none_or(str::is_empty)
    {
        decor.set_prefix("\n");
    }
}

/// Lists of short items (one or two plain values each, like `{ label, value }`) are written
/// inline, one item per line, as in the docs: `ids = [{ label = "…", value = "…" }, …]`.
/// Only affects new keys and new files; the merge keeps the form a file already uses.
fn inline_short_lists(table: &mut toml_edit::Table) {
    use toml_edit::{Array, Item, Value};
    for (mut key, item) in table.iter_mut() {
        match item {
            Item::Table(t) => inline_short_lists(t),
            Item::ArrayOfTables(arr) => {
                for t in arr.iter_mut() {
                    inline_short_lists(t);
                }
                // Only `{ label, value }` items (IDs, bank fields): anything richer stays `[[…]]`,
                // because the merge keeps a file's form when items later grow.
                let short = arr.iter().all(|t| {
                    t.iter().all(|(k, v)| {
                        matches!(k, "label" | "value") && v.as_value().is_some_and(|v| v.is_str())
                    })
                });
                if short && !arr.is_empty() {
                    let mut out = Array::new();
                    for t in arr.iter() {
                        let mut v = Value::InlineTable(t.clone().into_inline_table());
                        v.decor_mut().set_prefix("\n  ");
                        out.push_formatted(v);
                    }
                    out.set_trailing_comma(true);
                    out.set_trailing("\n");
                    *item = Item::Value(Value::Array(out));
                    // The key was a `[[header]]`; as a value it needs the usual `key = ` spacing.
                    key.leaf_decor_mut().set_prefix("");
                    key.leaf_decor_mut().set_suffix(" ");
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
