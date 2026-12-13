use crate::vault::Result;

/// Where passwords live, never the vault (decision 0025). Adapters: the OS keychain; a file or
/// memory in tests and the e2e run.
pub trait Secrets: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn set(&self, key: &str, secret: &str) -> Result<()>;
    /// Removing one that isn't there is fine.
    fn delete(&self, key: &str) -> Result<()>;
}
