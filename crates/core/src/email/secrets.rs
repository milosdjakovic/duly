//! Where passwords live: the OS keychain, never the vault (decision 0025). Tests and the e2e run
//! use a file or memory instead, so they never touch the real keychain.

#[cfg(any(test, debug_assertions))]
use std::collections::BTreeMap;
#[cfg(debug_assertions)]
use std::path::PathBuf;

use super::fail;
use crate::model::EmailAccount;
use crate::vault::Result;

/// The keychain entries' service name.
pub const SERVICE: &str = "Duly SMTP";

pub trait Secrets: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn set(&self, key: &str, secret: &str) -> Result<()>;
    /// Removing one that isn't there is fine.
    fn delete(&self, key: &str) -> Result<()>;
}

/// The keychain user an account's password is stored under: `<username>@<host>`, so the same
/// account on a second machine finds its own entry.
pub fn key(account: &EmailAccount) -> String {
    format!(
        "{}@{}",
        account.username(),
        account.host.trim().to_lowercase()
    )
}

/// The system's: macOS Keychain, Windows Credential Manager, Secret Service on Linux. A debug
/// build started with `AGENT_SECRETS=<file>` keeps them in that file instead (tests, e2e).
pub fn system() -> Box<dyn Secrets> {
    #[cfg(debug_assertions)]
    if let Some(file) = std::env::var_os("AGENT_SECRETS") {
        return Box::new(FileSecrets(PathBuf::from(file)));
    }
    Box::new(Keychain)
}

pub struct Keychain;

fn keychain_error(e: keyring::Error) -> crate::vault::VaultError {
    fail(format!("The system keychain refused: {e}"))
}

impl Secrets for Keychain {
    fn get(&self, key: &str) -> Result<Option<String>> {
        let entry = keyring::Entry::new(SERVICE, key).map_err(keychain_error)?;
        match entry.get_password() {
            Ok(p) => Ok(Some(p)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(keychain_error(e)),
        }
    }
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        keyring::Entry::new(SERVICE, key)
            .and_then(|e| e.set_password(secret))
            .map_err(keychain_error)
    }
    fn delete(&self, key: &str) -> Result<()> {
        let entry = keyring::Entry::new(SERVICE, key).map_err(keychain_error)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(keychain_error(e)),
        }
    }
}

/// A JSON file of key → password. Only for debug builds' tests and e2e runs.
#[cfg(debug_assertions)]
pub struct FileSecrets(pub PathBuf);

#[cfg(debug_assertions)]
impl FileSecrets {
    fn read(&self) -> BTreeMap<String, String> {
        std::fs::read_to_string(&self.0)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }
    fn write(&self, all: &BTreeMap<String, String>) -> Result<()> {
        let text = serde_json::to_string_pretty(all).map_err(|e| fail(e.to_string()))?;
        std::fs::write(&self.0, text).map_err(|e| fail(e.to_string())) // allow-direct-write
    }
}

#[cfg(debug_assertions)]
impl Secrets for FileSecrets {
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.read().get(key).cloned())
    }
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        let mut all = self.read();
        all.insert(key.to_owned(), secret.to_owned());
        self.write(&all)
    }
    fn delete(&self, key: &str) -> Result<()> {
        let mut all = self.read();
        if all.remove(key).is_some() {
            self.write(&all)?;
        }
        Ok(())
    }
}

/// Held in memory, for tests.
#[cfg(test)]
#[derive(Default)]
pub struct Memory(pub std::sync::Mutex<BTreeMap<String, String>>);

#[cfg(test)]
impl Secrets for Memory {
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.0.lock().map_err(|_| fail("locked"))?.get(key).cloned())
    }
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        self.0
            .lock()
            .map_err(|_| fail("locked"))?
            .insert(key.to_owned(), secret.to_owned());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<()> {
        self.0.lock().map_err(|_| fail("locked"))?.remove(key);
        Ok(())
    }
}
