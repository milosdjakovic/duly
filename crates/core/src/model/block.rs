//! `blocks/<slug>.toml`: a reusable piece of invoice content. Format: docs/vault-format/blocks.md,
//! decision 0015. Which blocks a new invoice gets: `crate::blocks::chosen`.

use serde::{Deserialize, Serialize};

use super::Extra;
use crate::vault::{Record, Result, VaultPath};

/// Where a block prints, in print order. A placement the app doesn't know sorts last.
pub const PLACEMENTS: [&str; 6] = [
    "from",
    "to",
    "before_lines",
    "after_lines",
    "payment",
    "footer",
];

/// Only `title` is required. Optional keys stay optional so a save writes only what the file had
/// or the user filled in.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Block {
    /// Name in the app; not printed.
    #[serde(default)]
    pub title: String,
    /// Printed above the block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// One of [`PLACEMENTS`]; none = `after_lines`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placement: Option<String>,
    /// Among blocks at the same placement, lower first; none = 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    /// Added to every new invoice its `when` matches; none = false (only when listed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Labeled values, printed as a small table.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<BlockField>,
    /// Who asked for it or confirmed it; not printed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<BlockWhen>,
    /// Keys the app doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct BlockField {
    /// For placeholders (`{{blocks.<slug>.fields.<key>}}`); from the label when created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Every list given must match; an empty list matches anything.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct BlockWhen {
    /// The client's country is in one of these groups (`[country_groups]` in vault.toml).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub country_groups: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub countries: Vec<String>,
    /// The client's country is none of these (a client without a country matches).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_countries: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub currencies: Vec<String>,
    /// The billing company is one of these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub identities: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clients: Vec<String>,
    /// The client or the invoice has one of these tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// `invoice` | `credit_note`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<String>,
    /// Keys the app doesn't know (rules of later versions), kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl Record for Block {
    const KIND: &'static str = "block";
}

impl Block {
    pub const ROOT: &'static str = "blocks";

    pub fn path(slug: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(slug)?;
        VaultPath::fixed(Self::ROOT).join(&format!("{slug}.toml"))
    }

    pub fn is_auto(&self) -> bool {
        self.auto.unwrap_or(false)
    }

    /// Position of the placement in print order.
    pub fn rank(&self) -> usize {
        let p = self.placement.as_deref().unwrap_or("after_lines");
        PLACEMENTS
            .iter()
            .position(|x| *x == p)
            .unwrap_or(PLACEMENTS.len())
    }
}
