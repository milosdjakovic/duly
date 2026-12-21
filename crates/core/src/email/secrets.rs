//! Where passwords live: never the vault (decision 0025). The keychain adapter is in
//! `duly-adapters`; tests use [`Memory`].

#[cfg(test)]
use std::collections::BTreeMap;

#[cfg(test)]
use super::fail;
use crate::model::EmailAccount;
#[cfg(test)]
use crate::vault::Result;

/// The keychain entries' service name.
pub const SERVICE: &str = "Duly SMTP";

pub use crate::ports::Secrets;

/// The keychain user an account's password is stored under: `<username>@<host>`, so the same
/// account on a second machine finds its own entry. A signed-in account's refresh token is under
/// `<provider>:<address signed in as>`.
pub fn key(account: &EmailAccount) -> String {
    match account.provider.as_deref() {
        Some(provider) => format!("{provider}:{}", account.username().trim().to_lowercase()),
        None => format!(
            "{}@{}",
            account.username(),
            account.host.trim().to_lowercase()
        ),
    }
}

/// Where an account's own OAuth client secret is kept (Google's; Microsoft's need none).
pub fn client_secret_key(client_id: &str) -> String {
    format!("client-secret:{}", client_id.trim())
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
