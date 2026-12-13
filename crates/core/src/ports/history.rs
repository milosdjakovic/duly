use serde::Serialize;

/// One recorded change, for Settings → Vault → History.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct VaultChange {
    pub id: String,
    /// RFC 3339.
    pub at: String,
    /// The first line.
    pub message: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Created,
    Changed,
    Deleted,
}

/// A file that differs from the last record: its path in the vault, and its text (the old text
/// when deleted) when it is text.
#[derive(Debug, Clone, PartialEq)]
pub struct FileChange {
    pub path: String,
    pub kind: ChangeKind,
    pub text: Option<String>,
}

/// A vault's history (decision 0032). The core decides when to record and words each change
/// (`crate::history`); an adapter only stores and lists. Adapters: git outside the vault (now);
/// a journal inside the vault (F048) or the vault server (later).
pub trait History: Send + Sync {
    /// Whether history is kept for this vault.
    fn kept(&self) -> bool;
    /// Starts keeping it (or resumes), recording the vault as it is now.
    fn start(&self, now: &str, message: &str) -> Result<(), String>;
    /// Deletes what's recorded.
    fn delete(&self) -> Result<(), String>;
    /// Records the vault as it is now if anything changed since the last record; `message` words
    /// the changes. Returns the message recorded.
    fn record(
        &self,
        now: &str,
        message: &dyn Fn(&[FileChange]) -> String,
    ) -> Result<Option<String>, String>;
    /// The latest `n` changes, newest first.
    fn log(&self, n: usize) -> Result<Vec<VaultChange>, String>;
    /// The text of `path` as recorded in change `id`.
    fn file_at(&self, id: &str, path: &str) -> Result<Option<String>, String>;
    /// Whether it can be published to a repository the user names (git can push; a journal in
    /// the vault travels with it and needs none).
    fn can_publish(&self) -> bool;
    fn publish(&self, remote: &str) -> Result<(), String>;
}
