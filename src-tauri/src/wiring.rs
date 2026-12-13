//! The desktop app's adapters, built in this one place (decision 0032): the core sees only its
//! ports. Another program (the `duly` command, later the server) wires its own.

use std::path::Path;

use duly_core::ports::{Changes, History, Mailer, Secrets, Settings};

/// Passwords: the system keychain (a file in debug runs started with `AGENT_SECRETS`).
pub fn secrets() -> Box<dyn Secrets> {
    duly_adapters::keychain::system()
}

/// Email: SMTP from the user's own account, its password from [`secrets`].
pub fn mailer() -> Box<dyn Mailer> {
    Box::new(duly_adapters::smtp::SmtpMailer { secrets: secrets() })
}

/// A vault's history: git, outside the vault, in this computer's app data folder `config_dir`.
pub fn history(config_dir: &Path, vault: &Path) -> Box<dyn History> {
    Box::new(duly_adapters::git::GitHistory::new(config_dir, vault))
}

/// Changes made to the open vault outside the app: watching its folder.
pub fn changes() -> Box<dyn Changes> {
    Box::new(duly_adapters::watch::FolderWatcher {
        timing: duly_adapters::watch::Timing::APP,
    })
}

/// This computer's app settings: `config.toml` in the app's data folder `config_dir`.
pub fn settings(config_dir: &Path) -> Box<dyn Settings> {
    Box::new(crate::config::ConfigStore::new(config_dir))
}
