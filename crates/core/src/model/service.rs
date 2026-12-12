//! `services.toml`: the price list and clients' own prices, one file.
//! Format: docs/vault-format/service.md.

use serde::{Deserialize, Serialize};

use super::Extra;
use crate::vault::{Record, VaultPath};

/// The whole file: every service and every client price.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ServiceList {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub services: Vec<Service>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub client_rates: Vec<ClientRate>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// One entry of the price list. Only `slug` and `name` are required; the rest are a line's
/// defaults.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Service {
    /// The id: from the name when created, never changed (schedules and client prices use it).
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub name: String,
    /// Default line text, may use placeholders; none = the name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `hour` | `day` | `week` | `month` | `item` | `fixed` | free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Minor units of `currency`; none = typed on each line.
    // Minor units fit a JS number exactly (below 2^53); specta refuses i64.
    #[specta(type = Option<f64>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<i64>,
    /// ISO 4217; none = the invoice's currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Tax code id (tax.md); none = automatic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// A client's own price for a service.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ClientRate {
    /// The client's file name.
    #[serde(default)]
    pub client: String,
    /// The service's id.
    #[serde(default)]
    pub service: String,
    /// Minor units of `currency`.
    // Minor units fit a JS number exactly (below 2^53); specta refuses i64.
    #[specta(type = Option<f64>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<i64>,
    /// ISO 4217; none = the service's currency.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl Record for ServiceList {
    const KIND: &'static str = "services";
}

impl ServiceList {
    pub const FILE: &'static str = "services.toml";

    pub fn path() -> VaultPath {
        VaultPath::fixed(Self::FILE)
    }
}

#[cfg(test)]
mod tests;
