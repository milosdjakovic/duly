use crate::email::outgoing::Outgoing;
use crate::model::EmailAccount;
use crate::vault::Result;

/// Sends one email from one of the user's accounts and returns its Message-ID. Blocks: callers
/// run it off the vault lock. Adapters: SMTP with the password from [`super::Secrets`] (now);
/// the vault server (later). What to send, and when, stays in the core.
pub trait Mailer: Send + Sync {
    fn send(&self, account: &EmailAccount, email: &Outgoing) -> Result<String>;
}
