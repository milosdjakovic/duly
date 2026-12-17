//! Email (F011, decisions 0005 and 0025): accounts in `vault.toml`, passwords in the OS keychain,
//! sending through the `Mailer` port (SMTP in `duly-adapters`), invoice emails from Markdown templates.
//! See docs/architecture/email.md.

pub mod accounts;
pub mod batch;
pub mod invoice;
#[cfg(test)]
mod invoice_tests;
pub mod outgoing;
pub mod reminder;
pub mod secrets;
pub mod send;
pub mod templates;
#[cfg(test)]
mod templates_tests;
#[cfg(test)]
mod tests;

use crate::model::EmailAccount;
use crate::ports::Mailer;
use crate::vault::{Result, VaultError};

/// An email error with this message.
pub fn fail(message: impl Into<String>) -> VaultError {
    VaultError::Email {
        message: message.into(),
    }
}

/// An email sent: its Message-ID, and why its copy in Sent didn't save, if it didn't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivered {
    pub id: String,
    pub copy_problem: Option<String>,
}

/// Sends `email` through `account`, then, when the account saves copies (MAIL-17), appends the
/// same message to its Sent folder. A copy that fails never undoes the send (MAIL-18): it's
/// returned as `copy_problem`, for the screen to say.
pub fn deliver(
    mailer: &dyn Mailer,
    account: &EmailAccount,
    email: &outgoing::Outgoing,
) -> Result<Delivered> {
    let sent = mailer.send(account, email)?;
    let copy_problem = account
        .save_to_sent
        .then(|| mailer.save_copy(account, &sent.message).err())
        .flatten()
        .map(|e| format!("The email went, but its copy wasn't saved to Sent: {e}"));
    Ok(Delivered {
        id: sent.id,
        copy_problem,
    })
}
