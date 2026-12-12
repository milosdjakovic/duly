//! `tax.toml`: tax codes (category, rate, note) and the default. Format and the chain that picks
//! a line's code: docs/vault-format/tax.md, decisions 0017 and 0020.

use serde::{Deserialize, Serialize};

use super::Extra;
use crate::vault::{Record, VaultPath};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct TaxFile {
    /// The code used when nothing more specific is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub codes: Vec<TaxCode>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// A tax treatment. Optional keys stay optional so a save writes only what the file had or the
/// user filled in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct TaxCode {
    /// From the label when created, never changed (services, clients and invoices use it).
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    /// EN 16931 / UNCL 5305: S, Z, E, AE, K, G, O, L, M.
    #[serde(default)]
    pub category: String,
    /// Basis points: 2000 = 20 %. None = 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_bp: Option<u32>,
    /// A standard reason code, e.g. `VATEX-EU-AE`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exemption_code: Option<String>,
    /// Printed once per invoice that uses the code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Who confirmed the wording; not printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// None = true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts_toward_threshold: Option<bool>,
    /// When the code is used automatically; none = only when named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<TaxWhen>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Every list given must match.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct TaxWhen {
    /// The client's country is one of these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub countries: Vec<String>,
    /// The client's country is none of these (a client without a country matches).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_countries: Vec<String>,
    /// The billing company is one of these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identities: Vec<String>,
    /// Keys the app doesn't know (rule keys of later features), kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl TaxCode {
    pub fn rate(&self) -> u32 {
        self.rate_bp.unwrap_or(0)
    }

    pub fn counts(&self) -> bool {
        self.counts_toward_threshold.unwrap_or(true)
    }
}

impl TaxWhen {
    /// Whether a line for a client in `country`, billed by `company`, gets this code. Unknown
    /// rule keys (in `extra`) make it never match: the app can't tell.
    pub fn matches(&self, country: Option<&str>, company: Option<&str>) -> bool {
        let has = |list: &[String], v: Option<&str>| {
            v.is_some_and(|v| list.iter().any(|x| x.eq_ignore_ascii_case(v)))
        };
        self.extra.is_empty()
            && (self.countries.is_empty() || has(&self.countries, country))
            && !has(&self.not_countries, country)
            && (self.identities.is_empty() || has(&self.identities, company))
    }
}

impl Record for TaxFile {
    const KIND: &'static str = "tax";
}

impl TaxFile {
    pub const FILE: &'static str = "tax.toml";

    pub fn path() -> VaultPath {
        VaultPath::fixed(Self::FILE)
    }

    pub fn code(&self, id: &str) -> Option<&TaxCode> {
        self.codes.iter().find(|c| c.id == id)
    }
}

#[cfg(test)]
mod tests;
