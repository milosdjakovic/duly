use crate::vault::{Result, VaultPath};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: VaultPath,
    pub kind: EntryKind,
}

/// Storage of vault files (text, and the odd image). Knows nothing about TOML or records;
/// [`crate::vault::Vault`] does. Adapters: a folder (`FileVault`); later the vault server.
pub trait VaultStore: Send + Sync {
    /// The file's text, or `None` if it doesn't exist.
    fn read(&self, path: &VaultPath) -> Result<Option<String>>;

    /// The file's bytes (an image), or `None` if it doesn't exist.
    fn read_bytes(&self, path: &VaultPath) -> Result<Option<Vec<u8>>>;

    /// Creates or replaces a file atomically: readers see either the old or the new content,
    /// never a partial file. Creates missing folders.
    fn write(&self, path: &VaultPath, text: &str) -> Result<()>;

    /// [`Self::write`] for files that aren't text, such as a logo.
    fn write_bytes(&self, path: &VaultPath, bytes: &[u8]) -> Result<()>;

    /// Whether a file or folder exists at `path`.
    fn exists(&self, path: &VaultPath) -> bool;

    /// Files and folders directly inside `dir`, sorted by name. Hidden entries (starting with
    /// `.`) and leftover temporary files are skipped. A missing folder lists as empty.
    fn list(&self, dir: &VaultPath) -> Result<Vec<Entry>>;

    /// Moves a file into the vault's trash instead of deleting it.
    fn trash(&self, path: &VaultPath) -> Result<()>;
}
