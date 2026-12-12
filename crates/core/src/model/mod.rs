//! Domain types stored in the vault. Formats: docs/vault-format/.

mod block;
mod client;
mod extra;
mod identity;
mod invoice;
mod schedule;
mod service;
mod tax;
mod vault_settings;

pub use block::{Block, BlockField, BlockWhen, PLACEMENTS};
pub use client::{Client, ClientPdf, Contacts};
pub use extra::Extra;
pub use identity::{
    CustomField, Identity, Labeled, Numbering, PaymentAccount, TaxThreshold, abroad_or_home,
};
pub use invoice::{
    HistoryEntry, Invoice, InvoiceBlock, InvoiceNumbering, Line, LineTax, Party, Payment, Period,
    Snapshot, TaxSummary, Totals,
};
pub use schedule::{Schedule, ScheduleLine, ScheduleQuantity};
pub use service::{ClientRate, Service, ServiceList};
pub use tax::{TaxCode, TaxFile, TaxWhen};

pub use vault_settings::{
    CountryGroups, DueTerms, EmailAccount, EmailChoice, VaultDefaults, VaultSettings,
};
