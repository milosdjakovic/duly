use crate::email::outgoing::Outgoing;
use crate::model::EmailAccount;
use crate::vault::Result;

/// An email as it went: its Message-ID, and the message itself, for a copy in Sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub id: String,
    pub message: Vec<u8>,
}

/// Sends email from one of the user's accounts. Blocks: callers run it off the vault lock.
/// Adapters: SMTP and IMAP with the password from [`super::Secrets`] (now); the vault server
/// (later). What to send, and when, and whether to keep a copy, stays in the core
/// ([`crate::email::deliver`]).
pub trait Mailer: Send + Sync {
    fn send(&self, account: &EmailAccount, email: &Outgoing) -> Result<Sent>;
    /// Appends `message`, as [`Mailer::send`] returned it, to the account's Sent folder.
    fn save_copy(&self, account: &EmailAccount, message: &[u8]) -> Result<()>;
}
