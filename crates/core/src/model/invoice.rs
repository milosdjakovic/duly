//! An invoice: a draft in `drafts/<id>.toml` that follows the current records, or an issued one
//! in `invoices/<company>/<year>/<number-slug>.toml` holding a snapshot of everything it printed.
//! Format: docs/vault-format/invoice.md. Computing and numbering: `crate::invoices`.

use serde::{Deserialize, Serialize};

use super::{Extra, Labeled};
use crate::vault::{Record, Result, VaultPath};

/// Only what was typed is stored on a draft; issuing fills in the rest (number, snapshot, blocks,
/// tax, totals), and from then on the file is what prints.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Invoice {
    /// Given at issue (decision 0022); none on a draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// `invoice` | `credit_note` | `quote` (v7, in `quotes/`); none = invoice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// For a credit note: the number of the invoice it corrects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credits: Option<String>,
    /// `draft` | `issued` | `sent` | `partially_paid` | `paid` (later: `cancelled`).
    #[serde(default)]
    pub status: String,
    /// The schedule that made it, if one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<String>,
    /// A tax code for every line without its own (decision 0026); none = automatic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,
    /// The billing company's folder name; none = the client's, else the vault's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// The client's file name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// ISO 4217; none = the client's, else the company's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// The day it was issued; a draft gets today's when issued (decision 0018).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_date: Option<String>,
    /// The date of supply; none = the period's end, else the issue date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supply_date: Option<String>,
    /// None on a draft = from the terms (client, company, vault) when issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// A quote's last day (v7); none on a draft quote = 30 days after its issue date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<String>,
    /// On an invoice made from a quote (v7): the quote's number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// What the whole invoice covers, when it covers a period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<Period>,
    /// Printed after the lines and blocks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// PDF template name; none = the client's, the vault's, then `default`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// PDF layout, `simple` or `detailed`; none = the client's, then `simple`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Which series the number belongs to; written at issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numbering: Option<InvoiceNumbering>,
    /// Copied from the company and client at issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Snapshot>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<Line>,
    /// Blocks besides the automatic ones (slugs), as on a client.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add_blocks: Vec<String>,
    /// Automatic blocks left off this invoice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_blocks: Vec<String>,
    /// On a draft: text written for this invoice only. Issued: every block, rendered.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<InvoiceBlock>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tax_summary: Vec<TaxSummary>,
    /// Stored at issue for reports; recomputed on every save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub totals: Option<Totals>,
    /// Money received for it (F012); the status follows them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payments: Vec<Payment>,
    /// Append-only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<HistoryEntry>,
    /// Keys the app doesn't know (payments, schedule… until their features), kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// First and last day, ISO dates.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Period {
    pub start: String,
    pub end: String,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// What a number was made from, so the next one in its series is found without parsing numbers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct InvoiceNumbering {
    /// The series' prefix (the client's, or the company's).
    #[serde(default)]
    pub prefix: String,
    /// The year the series counts in (the issue date's).
    #[serde(default)]
    pub year: i32,
    #[serde(default)]
    pub seq: u32,
    /// The pattern the number was made with; the series keeps it.
    #[serde(default)]
    pub pattern: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq_padding: Option<u32>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Snapshot {
    #[serde(default)]
    pub from: Party,
    #[serde(default)]
    pub to: Party,
    /// The paper it was issued on (v5); none = A4, as every invoice before v5 was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    /// The language, date format and number format it was issued in (v8); none = the client's now,
    /// as before v8.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_format: Option<String>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// One side of the invoice, as printed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Party {
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub address: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<Labeled>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// The bank account's fields (the FROM side only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payment: Vec<Labeled>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// An amount (a piece of work), or quantity × rate (a period of work, hours…).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Line {
    #[serde(default)]
    pub description: String,
    /// Up to 3 decimals; none = an amount line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Minor units per unit.
    #[specta(type = Option<f64>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<i64>,
    /// Minor units: quantity × rate, rounded half away from zero; typed when there's no rate.
    #[specta(type = f64)]
    #[serde(default)]
    pub amount: i64,
    /// Named on the line: `code` alone. Issued: the code with its category and rate as they were.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<LineTax>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<Period>,
    /// The service it started from, for reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Keys the app doesn't know (discounts…), kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct LineTax {
    #[serde(default)]
    pub code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_bp: Option<u32>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// A block as printed on this invoice; `slug` empty for text written here only.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct InvoiceBlock {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub slug: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Labeled>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Tax per category and rate, on the sum of those lines.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct TaxSummary {
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub rate_bp: u32,
    #[specta(type = f64)]
    #[serde(default)]
    pub base: i64,
    #[specta(type = f64)]
    #[serde(default)]
    pub tax: i64,
    /// The codes' notes, printed once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exemption_code: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Totals {
    #[specta(type = f64)]
    #[serde(default)]
    pub subtotal: i64,
    #[specta(type = f64)]
    #[serde(default)]
    pub tax: i64,
    #[specta(type = f64)]
    #[serde(default)]
    pub total: i64,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Money received for an invoice, in its currency.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Payment {
    /// YYYY-MM-DD.
    #[serde(default)]
    pub date: String,
    /// Minor units of the invoice's currency.
    #[specta(type = f64)]
    #[serde(default)]
    pub amount: i64,
    /// `bank`, `cash`, `card`, or anything written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Path to a bank notice or statement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
    /// What arrived, when it was paid in another currency: minor units of `received_currency`
    /// (F043). A VAT limit counted by payments adds this.
    #[specta(type = Option<f64>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub received_currency: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct HistoryEntry {
    /// RFC 3339.
    #[serde(default)]
    pub at: String,
    /// `created` | `issued` | `edited` | `sent` | `paid` | `payment_removed` | `reminded` |
    /// `unlocked` | `cancelled` (and others; see docs/vault-format/invoice.md).
    #[serde(default)]
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl Record for Invoice {
    const KIND: &'static str = "invoice";
}

impl Invoice {
    pub const ROOT: &'static str = "invoices";
    pub const DRAFTS: &'static str = "drafts";
    /// Quotes (v7): `quotes/<id>.toml`, draft or sent; the file stays where it is.
    pub const QUOTES: &'static str = "quotes";

    pub fn quote_path(id: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(id)?;
        VaultPath::fixed(Self::QUOTES).join(&format!("{id}.toml"))
    }

    /// A quote: sent before the work, never owed (#7).
    pub fn is_quote(&self) -> bool {
        self.kind.as_deref() == Some("quote")
    }

    pub fn draft_path(id: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(id)?;
        VaultPath::fixed(Self::DRAFTS).join(&format!("{id}.toml"))
    }

    /// `invoices/<company>/<year>/<number-slug>.toml`.
    pub fn issued_path(identity: &str, year: i32, number: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(identity)?;
        let slug = crate::records::word(number, '-', "invoice");
        VaultPath::fixed(Self::ROOT)
            .join(identity)?
            .join(&year.to_string())?
            .join(&format!("{slug}.toml"))
    }

    /// Not numbered yet. A numbered file marked `draft` (the meaning before issuing existed: not
    /// sent yet) is issued.
    pub fn is_draft(&self) -> bool {
        self.number.is_none() && (self.status.is_empty() || self.status == "draft")
    }

    /// A credit note: it corrects the invoice `credits` names.
    pub fn is_credit_note(&self) -> bool {
        self.kind.as_deref() == Some("credit_note")
    }

    /// `draft`, `issued`, `sent`… as the app treats it.
    pub fn state(&self) -> &str {
        match self.status.as_str() {
            "" | "draft" if self.number.is_some() => "issued",
            "" => "draft",
            s => s,
        }
    }
}
