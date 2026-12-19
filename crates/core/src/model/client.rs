//! `clients/<slug>.toml`: someone the user invoices. Format: docs/vault-format/client.md.
//!
//! Keys of features that don't exist yet (`[pdf]`, `[email]`…) are
//! kept in `extra` until their feature gives them a field.

use serde::{Deserialize, Serialize};

use super::{CustomField, DueTerms, Extra, Labeled, Numbering};
use crate::vault::{Record, Result, VaultPath};

/// The TO side of an invoice. Only `name` is required; empty means "use my defaults".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Client {
    pub name: String,
    /// ISO 3166 alpha-2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Free-form lines, printed as they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub address: Vec<String>,
    /// Registration and tax numbers, in print order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<Labeled>,
    /// Folder name of the company that bills this client; none = the default company.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// ISO 4217; none = the company's default currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Tax code id for this client's lines; none = automatic (tax.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,
    /// Language of what they receive, the PDF's words, the email and month names, e.g. `en`, `sr`;
    /// none = the vault's (docs/product/behaviour/languages.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Date format for placeholders, e.g. `D. MMMM YYYY`; none = the vault's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    /// How amounts print, as an example: `1.234,56`, `1 234,56` (v8); none = the vault's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_format: Option<String>,
    /// Printed after the invoice lines, after any blocks there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Blocks on their invoices besides the automatic ones (slugs).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
    /// Automatic blocks left off their invoices.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_blocks: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Who gets the invoice email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contacts: Option<Contacts>,
    /// `scope = "client"` gives the client its own counter (and `prefix`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numbering: Option<Numbering>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<DueTerms>,
    /// How this client's invoices print and where their PDFs go.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf: Option<ClientPdf>,
    /// `[email]`: the account and template for this client's invoice emails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<super::EmailChoice>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom: Vec<CustomField>,
    /// Keys the app doesn't know (or doesn't edit yet), kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// `[pdf]`: the template, layout and output path for this client's invoices.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ClientPdf {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// `simple` or `detailed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Output path pattern with placeholders; none = the vault's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// Keys the app doesn't know (e.g. `payment_account`), kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Contacts {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cc: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bcc: Vec<String>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl Record for Client {
    const KIND: &'static str = "client";
}

impl Client {
    pub const ROOT: &'static str = "clients";

    /// Where the client with this file name (without `.toml`) lives.
    pub fn path(slug: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(slug)?;
        VaultPath::fixed(Self::ROOT).join(&format!("{slug}.toml"))
    }
}

#[cfg(test)]
mod tests;
