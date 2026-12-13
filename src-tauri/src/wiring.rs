//! The desktop app's adapters, built in this one place (decision 0032): the core sees only its
//! ports. Another program (the `duly` command, later the server) wires its own.

use duly_core::ports::{Mailer, Secrets};

/// Passwords: the system keychain (a file in debug runs started with `AGENT_SECRETS`).
pub fn secrets() -> Box<dyn Secrets> {
    crate::email::secrets::system()
}

/// Email: SMTP from the user's own account, its password from [`secrets`].
pub fn mailer() -> Box<dyn Mailer> {
    Box::new(crate::email::smtp::SmtpMailer { secrets: secrets() })
}
