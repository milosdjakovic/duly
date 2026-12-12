//! Keys Duly doesn't know, carried with the record or list item they were read from.

use serde::{Deserialize, Serialize};

/// Fields in a vault file that Duly doesn't know (typed by hand, or written by a newer Duly).
///
/// Every record and every nested table or list item has one, flattened:
/// `#[serde(flatten, default, skip_serializing_if = "Extra::is_empty")] pub extra: Extra`.
/// The fields then stay attached to their item while it is edited, moved or renamed in the app,
/// and are written back with it. The UI receives them as JSON and must send them back unchanged.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(transparent)]
pub struct Extra(
    #[specta(type = std::collections::BTreeMap<String, specta_typescript::Unknown>)] pub toml::Table,
);

impl Extra {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
