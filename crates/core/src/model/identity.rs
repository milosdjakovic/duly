//! `identities/<slug>/identity.toml`: one of the user's own companies (the app calls it a company).
//! Format: docs/vault-format/identity.md.

use serde::{Deserialize, Serialize};

use super::{DueTerms, Extra};
use crate::vault::{Record, Result, VaultPath};

/// The FROM side of an invoice. Only `name` is required.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Identity {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// ISO 3166 alpha-2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// Free-form lines, printed as they are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub address: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// File name in the company's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
    /// File name in the company's folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature_text: Option<String>,
    /// ISO 4217.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_currency: Option<String>,
    /// The PDF's paper, a Typst paper name: the app offers `a4` and `us-letter`; none = A4.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paper: Option<String>,
    /// Tax code id for clients in the company's country, or for every client when there's no
    /// `tax_abroad` (e.g. not VAT-registered); none = automatic (decision 0026).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,
    /// Tax code id for clients in any other country; none = the same as `tax`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_abroad: Option<String>,
    /// VAT registration limits to watch (F032, F043): Overview shows each one's running total.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tax_thresholds: Vec<TaxThreshold>,
    /// Registration and tax numbers, in print order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ids: Vec<Labeled>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub numbering: Option<Numbering>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<DueTerms>,
    /// The first account listed for a currency is that currency's default.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payment_accounts: Vec<PaymentAccount>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub custom: Vec<CustomField>,
    /// `[sending]`: the email account and template for this company's invoices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sending: Option<super::EmailChoice>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// The paper a PDF is on when nothing says otherwise.
pub const DEFAULT_PAPER: &str = "a4";

/// The paper named, trimmed, or A4 when none is named.
pub fn paper_or_default(paper: Option<&str>) -> &str {
    paper
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .unwrap_or(DEFAULT_PAPER)
}

impl Identity {
    /// The paper this company's PDFs are on.
    pub fn paper(&self) -> &str {
        paper_or_default(self.paper.as_deref())
    }

    /// The code this company names for a client in `client_country`: the abroad one when the
    /// client is in another country than the company (a client with no country is at home).
    pub fn tax_for(&self, client_country: Option<&str>) -> Option<&str> {
        abroad_or_home(
            self.tax.as_deref(),
            self.tax_abroad.as_deref(),
            self.country.as_deref(),
            client_country,
        )
    }
}

/// `abroad` when both countries are known and differ, else `home`; `abroad` falls back to `home`.
pub fn abroad_or_home<'a>(
    home: Option<&'a str>,
    abroad: Option<&'a str>,
    company_country: Option<&str>,
    client_country: Option<&str>,
) -> Option<&'a str> {
    match (company_country, client_country) {
        (Some(a), Some(b)) if !a.eq_ignore_ascii_case(b) => abroad.or(home),
        _ => home,
    }
}

/// A label and a value, e.g. an ID number or a bank field.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Labeled {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// How this company's invoices are numbered. All optional; the numbering feature fills the gaps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Numbering {
    /// With placeholders, e.g. `{{identity.prefix}}-{{seq}}/{{year}}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// `identity` | `client`: whose counter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// `yearly` | `never`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq_padding: Option<u32>,
    /// How quote numbers read (v7), e.g. `QT-{{seq}}`; none = `Q-{{seq}}/{{year}}`, padded to 2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_pattern: Option<String>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Turnover above which VAT registration becomes mandatory. Codes say what counts toward it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct TaxThreshold {
    /// Minor units of `currency`.
    // Minor units fit a JS number exactly (below 2^53); specta refuses i64.
    #[specta(type = Option<f64>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// ISO 4217.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// `rolling` (any `months` in a row, up to today) | `calendar-year` (this one) |
    /// `previous-year` (last calendar year).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub months: Option<u32>,
    /// What counts: `paid` (payments by their date) or `supplied` (invoices by date of supply,
    /// the default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// A name for it, when a company watches more than one ("This year").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct PaymentAccount {
    /// Stable reference for clients and invoices that pin this account. Given on save if missing.
    #[serde(default)]
    pub id: String,
    /// ISO 4217 codes this account takes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub currencies: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Labeled>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// A field of the user's own (docs/vault-format/custom-fields.md).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct CustomField {
    /// Used in placeholders; derived from the label when the field is created, then kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
    /// `text` | `multiline` | `number` | `date` | `link`.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Where it prints; `None` (or `false` in the file) means not printed.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "placement"
    )]
    #[specta(type = Option<String>)]
    pub show_on_pdf: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// `show_on_pdf = false` and a missing key both mean "not printed".
fn placement<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Raw {
        Flag(#[allow(dead_code)] bool),
        Place(String),
    }
    Ok(match Raw::deserialize(d)? {
        Raw::Flag(_) => None,
        Raw::Place(p) => Some(p),
    })
}

impl Record for Identity {
    const KIND: &'static str = "identity";
}

impl Identity {
    /// Where the company with this folder name lives.
    pub fn path(slug: &str) -> Result<VaultPath> {
        Self::folder(slug)?.join("identity.toml")
    }

    pub fn folder(slug: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(slug)?;
        VaultPath::fixed(Self::ROOT).join(slug)
    }

    pub const ROOT: &'static str = "identities";
}

#[cfg(test)]
mod tests;
