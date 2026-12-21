//! `vault.toml`: vault-wide settings. Format: docs/vault-format/README.md.

use serde::{Deserialize, Serialize};

use super::Extra;
use crate::vault::{Record, VaultPath};

/// Vault-wide defaults. Every field is optional; clients, identities and invoices override them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct VaultSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Slug of the identity selected by default for new invoices.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_identity: Option<String>,
    /// Date format for placeholders, e.g. `DD/MM/YYYY`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_format: Option<String>,
    /// Language of what clients receive, e.g. `en`, `sr`; a client's own comes first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// How amounts print, as an example: `1.234,56` (v8); none = the language's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<DueTerms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults: Option<VaultDefaults>,
    /// Named lists of countries (ISO 3166 alpha-2) that rules use, e.g. `eu`.
    #[serde(default, skip_serializing_if = "CountryGroups::is_empty")]
    pub country_groups: CountryGroups,
    /// Accounts invoices are emailed from (decision 0025). Passwords are in the keychain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub email_accounts: Vec<EmailAccount>,
    /// Keys Duly doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Due-date terms. Meanings of `type` beyond "net" are defined with the invoice editor (F009).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct DueTerms {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<u32>,
    /// Keys Duly doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct VaultDefaults {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_template: Option<String>,
    /// Output path pattern with placeholders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_output: Option<String>,
    /// Keys Duly doesn't know, kept with this table.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// An SMTP account. Everything but the password, which only the OS keychain holds.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct EmailAccount {
    /// Companies and clients name it; lowercase letters, digits and dashes.
    pub id: String,
    /// Shown in the app, e.g. "Work Gmail".
    #[serde(default)]
    pub name: String,
    /// The From address.
    #[serde(default)]
    pub email: String,
    /// The name recipients see; none = the company's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    /// `starttls` | `tls` | `none` (only for a server on this computer).
    #[serde(default)]
    pub security: String,
    /// Sign-in name; none = `email`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Bcc every invoice email to `email`, as SMTP keeps no Sent copy.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bcc_self: bool,
    /// v6: append each email the app sends to the account's Sent folder over IMAP (MAIL-17).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub save_to_sent: bool,
    /// v6: the IMAP server; none = `host` with `smtp.` changed to `imap.`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap_host: Option<String>,
    /// v6: none = 993 (IMAP over TLS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub imap_port: Option<u16>,
    /// v6: the folder copies go to; none = the one the server marks as Sent, else "Sent".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_folder: Option<String>,
    /// v9: signed in with `google` or `microsoft` (#6) instead of a password: sends through the
    /// Gmail API or Microsoft Graph; `host`, `port` and `security` aren't used. `username` is the
    /// address signed in as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// v9: the account's own OAuth client ID, instead of Duly's; its secret is in the keychain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Keys the app doesn't know, kept with this item.
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl EmailAccount {
    pub fn username(&self) -> &str {
        self.username
            .as_deref()
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .unwrap_or(self.email.trim())
    }

    /// The IMAP server copies go to: `imap_host`, else the SMTP host with `smtp.` → `imap.`.
    pub fn imap_host(&self) -> String {
        if let Some(h) = self
            .imap_host
            .as_deref()
            .map(str::trim)
            .filter(|h| !h.is_empty())
        {
            return h.to_owned();
        }
        let host = self.host.trim();
        match host.strip_prefix("smtp.") {
            Some(rest) => format!("imap.{rest}"),
            None => host.to_owned(),
        }
    }

    pub fn imap_port(&self) -> u16 {
        self.imap_port.filter(|p| *p > 0).unwrap_or(993)
    }

    /// The folder named for copies, if any.
    pub fn sent_folder(&self) -> Option<&str> {
        self.sent_folder
            .as_deref()
            .map(str::trim)
            .filter(|f| !f.is_empty())
    }
}

/// Which account and email template: a company's `[sending]`, a client's `[email]`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct EmailChoice {
    /// An `email_accounts` id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// `templates/email/<name>.md`, or the bundled `default`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Group name → its countries. Sorted by name.
pub type CountryGroups = std::collections::BTreeMap<String, Vec<String>>;

impl Record for VaultSettings {
    const KIND: &'static str = "vault";
}

impl VaultSettings {
    pub fn path() -> VaultPath {
        VaultPath::fixed("vault.toml")
    }
}
