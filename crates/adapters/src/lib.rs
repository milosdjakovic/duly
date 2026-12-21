//! The app's adapters (decision 0032): each implements one of the core's ports with an outside
//! library. Each program (the desktop app, the `duly` command) picks and wires its own; the core
//! never depends on this crate.

pub mod git;
pub mod imap;
pub mod keychain;
pub mod oauth;
pub mod smtp;
#[cfg(test)]
mod testserver;
pub mod watch;
