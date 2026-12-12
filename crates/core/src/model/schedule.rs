//! `schedules/<slug>.toml`: an invoice made again and again (or once, on demand) for a client:
//! the template the user tweaks. Format: docs/vault-format/schedule.md; periods: `crate::periods`.

use serde::{Deserialize, Serialize};

use super::Extra;
use crate::vault::{Record, Result, VaultPath};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Schedule {
    /// What it's called in the app; none = the client's name and the cadence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The client's file name.
    #[serde(default)]
    pub client: String,
    /// The billing company; none = the client's, else the vault's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// Paused schedules show no periods to bill.
    #[serde(default = "yes")]
    pub active: bool,
    /// `weekly` | `biweekly` | `monthly` | `quarterly` | `yearly` | `none` (a template made on
    /// demand, without periods).
    #[serde(default)]
    pub cadence: String,
    /// `full` | `workweek` (a week shown Monday to Friday).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_display: Option<String>,
    /// The first period's first day; periods follow from it.
    #[serde(default)]
    pub starts_on: String,
    /// The last day billed so far; moves on only when invoices are made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_billed_until: Option<String>,
    /// The period not over yet counts as one to bill (billing at the start of the week).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub include_current_period: bool,
    /// Several periods at once: one invoice with a line per period, instead of one each.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub combine: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Blocks to add besides the automatic ones, and automatic ones to leave off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_blocks: Vec<String>,
    /// Printed after the lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<ScheduleLine>,
    /// Keys the app doesn't know (issue_date rules, terms, mode… until they're used), kept.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

fn yes() -> bool {
    true
}

/// A line each invoice gets; `{{period.start}}` and the like are filled per period.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct ScheduleLine {
    /// Fills description, rate, unit and tax from the price list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// A number, or `"ask"`: entered per period when billing (SCHED-12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<ScheduleQuantity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Minor units; overrides the service's price.
    #[specta(type = Option<f64>)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<i64>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl Record for Schedule {
    const KIND: &'static str = "schedule";
}

impl Schedule {
    pub const ROOT: &'static str = "schedules";

    pub fn path(slug: &str) -> Result<VaultPath> {
        crate::vault::validate_slug(slug)?;
        VaultPath::fixed(Self::ROOT).join(&format!("{slug}.toml"))
    }
}

/// A schedule line's quantity: a number, or `"ask"` to enter it per period when billing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(untagged)]
pub enum ScheduleQuantity {
    Number(f64),
    Word(AskWord),
}

impl ScheduleQuantity {
    /// `quantity = "ask"`.
    pub const ASK: Self = Self::Word(AskWord::Ask);
}

/// The word `ask`, the only text a quantity may be.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum AskWord {
    Ask,
}
