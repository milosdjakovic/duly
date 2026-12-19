//! The invoicing app's core: the vault and everything done with it (invoices, numbering, tax,
//! PDFs, email, schedules, history). No UI and no Tauri, so the desktop app, the `duly` command
//! and later a server all use the same code (decision 0031, docs/architecture/platforms.md).

pub mod blocks;
pub mod clients;
pub mod clock;
mod cloud;
pub mod config;
pub mod conflicts;
pub mod dashboard;
pub mod email;
pub mod export;
pub mod history;
pub mod identities;
pub mod invoices;
pub mod language;
pub mod model;
pub mod money;
pub mod notify;
pub mod numbering;
pub mod pdf;
mod periods;
pub mod placeholders;
pub mod ports;
pub mod quotes;
pub mod records;
pub mod reports;
pub mod schedules;
pub mod services;
pub mod session;
pub mod setup;
pub mod tax;
mod threshold;
pub mod vault;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

#[cfg(test)]
mod boundary_tests;
