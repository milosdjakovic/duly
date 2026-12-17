//! Ports (decision 0032): the core's own interfaces to everything outside it. Adapters implement
//! them; each program (the desktop app, the command, later the server) wires its own, and tests
//! use fakes. A new outside dependency gets a port here first.

mod changes;
mod history;
mod mailer;
mod secrets;
mod settings;
mod vault_store;

pub use changes::{Change, Changes, Watching};
pub use history::{ChangeKind, FileChange, History, VaultChange};
pub use mailer::{Mailer, Sent};
pub use secrets::Secrets;
pub use settings::Settings;
pub use vault_store::{Entry, EntryKind, VaultStore};
