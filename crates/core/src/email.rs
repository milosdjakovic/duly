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

use crate::vault::VaultError;

/// An email error with this message.
pub fn fail(message: impl Into<String>) -> VaultError {
    VaultError::Email {
        message: message.into(),
    }
}
