//! Email accounts in `vault.toml` (`[[email_accounts]]`), their passwords in the keychain.

use serde::{Deserialize, Serialize};

use super::fail;
use super::outgoing::{LOCAL_HOSTS, Outgoing, is_address};
use super::secrets::{Secrets, client_secret_key, key};
use crate::model::{EmailAccount, VaultSettings};
use crate::records::{revision, word};
use crate::vault::{Result, Vault, VaultError};

/// An account as Settings shows it: never the password, only whether one is saved.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct AccountView {
    pub account: EmailAccount,
    pub has_password: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct AccountsState {
    pub accounts: Vec<AccountView>,
    /// Revision of `vault.toml` when read.
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum AccountChange {
    Done {
        id: String,
        revision: String,
    },
    /// `vault.toml` changed since it was read; nothing changed.
    ChangedOnDisk,
}

/// A provider's settings, to start an account from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
pub struct Preset {
    pub id: String,
    pub label: String,
    pub host: String,
    pub port: u16,
    pub security: String,
    /// Where the password comes from.
    pub help: String,
    /// The provider puts what goes through its SMTP in Sent itself: a copy would be a second one.
    pub saves_sent: bool,
    /// Signed in with this provider instead of a password: `google`, `microsoft`.
    pub provider: Option<String>,
}

pub fn presets() -> Vec<Preset> {
    let p = |id: &str, label: &str, host: &str, port, security: &str, help: &str| Preset {
        id: id.into(),
        label: label.into(),
        host: host.into(),
        port,
        security: security.into(),
        help: help.into(),
        saves_sent: matches!(id, "gmail" | "google" | "microsoft"),
        provider: None,
    };
    vec![
        p(
            "gmail",
            "Gmail",
            "smtp.gmail.com",
            587,
            "starttls",
            "Use an app password, not your Google password: Google Account, Security, 2-Step Verification, App passwords. It needs 2-Step Verification on.",
        ),
        p(
            "icloud",
            "iCloud Mail",
            "smtp.mail.me.com",
            587,
            "starttls",
            "Use an app-specific password from account.apple.com, Sign-In and Security. The user name is your iCloud address.",
        ),
        p(
            "fastmail",
            "Fastmail",
            "smtp.fastmail.com",
            465,
            "tls",
            "Use an app password from Fastmail's Settings, Privacy & Security, Manage app passwords.",
        ),
        Preset {
            provider: Some("google".into()),
            ..p(
                "google",
                "Google, signed in",
                "",
                0,
                "",
                "Sign in with your Google account: Duly may only send email for you, never read it. Gmail keeps what it sends in Sent.",
            )
        },
        Preset {
            provider: Some("microsoft".into()),
            ..p(
                "microsoft",
                "Microsoft, signed in",
                "",
                0,
                "",
                "Sign in with your Microsoft account (Outlook.com, Hotmail, Microsoft 365): Duly may only send email for you, never read it. Outlook keeps what it sends in Sent.",
            )
        },
        p(
            "other",
            "Other",
            "",
            587,
            "starttls",
            "Your provider's SMTP server, port and sign-in, as their help pages list them.",
        ),
    ]
}

fn settings(vault: &Vault) -> Result<(VaultSettings, String)> {
    let (s, text) = vault
        .load_with_text::<VaultSettings>(&VaultSettings::path())?
        .unwrap_or_default();
    Ok((s, revision(&text)))
}

pub fn load(vault: &Vault, secrets: &dyn Secrets) -> Result<AccountsState> {
    let (s, revision) = settings(vault)?;
    let accounts = s
        .email_accounts
        .into_iter()
        .map(|account| {
            // A keychain that can't be read shows as "no password", to be entered again.
            let has_password = secrets.get(&key(&account)).ok().flatten().is_some();
            AccountView {
                account,
                has_password,
            }
        })
        .collect();
    Ok(AccountsState { accounts, revision })
}

pub fn find(vault: &Vault, id: &str) -> Result<EmailAccount> {
    settings(vault)?
        .0
        .email_accounts
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| {
            fail(format!(
                "There is no email account \"{id}\" in Settings, Email."
            ))
        })
}

fn invalid(message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: VaultSettings::path().to_string(),
        message: message.into(),
    }
}

/// The providers an account can sign in with (#6).
pub const PROVIDERS: [&str; 2] = ["google", "microsoft"];

/// Cleaned and checked, or why not.
fn clean(mut a: EmailAccount) -> Result<EmailAccount> {
    a.name = a.name.trim().to_owned();
    a.email = a.email.trim().to_owned();
    a.host = a.host.trim().to_lowercase();
    a.security = a.security.trim().to_owned();
    a.username = a
        .username
        .map(|u| u.trim().to_owned())
        .filter(|u| !u.is_empty() && *u != a.email);
    a.from_name = a
        .from_name
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty());
    if a.name.is_empty() {
        return Err(invalid("An account needs a name, like Work Gmail."));
    }
    if a.email.is_empty() || !is_address(&a.email) {
        return Err(invalid(format!("\"{}\" isn't an email address.", a.email)));
    }
    a.client_id = a
        .client_id
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty());
    if let Some(provider) = a.provider.as_deref() {
        if !PROVIDERS.contains(&provider) {
            return Err(invalid(format!(
                "\"{provider}\" can't sign in: an account signs in with Google or Microsoft, or uses a password."
            )));
        }
        // Sent through the provider's API, which keeps its own copy in Sent.
        a.host = String::new();
        a.port = 0;
        a.security = String::new();
        a.save_to_sent = false;
        a.imap_host = None;
        a.imap_port = None;
        a.sent_folder = None;
        return Ok(a);
    }
    a.client_id = None;
    if a.host.is_empty() || a.host.contains(char::is_whitespace) {
        return Err(invalid("Add the server's name, like smtp.gmail.com."));
    }
    if a.port == 0 {
        return Err(invalid("Add the server's port, like 587."));
    }
    match a.security.as_str() {
        "starttls" | "tls" => {}
        "none" if LOCAL_HOSTS.contains(&a.host.as_str()) => {}
        "none" => {
            return Err(invalid(
                "Sending without encryption is only for a server on this computer.",
            ));
        }
        _ => return Err(invalid("Security is STARTTLS, TLS or none.")),
    }
    Ok(a)
}

/// Adds an account (`old` none) or changes account `old`. A given password goes to the keychain
/// only; without one, a saved password follows the account if its sign-in changed. For an account
/// signed in with Google or Microsoft, `password` is its own client's secret, if any.
pub fn save(
    vault: &Vault,
    secrets: &dyn Secrets,
    old: Option<&str>,
    account: EmailAccount,
    password: Option<&str>,
    base: &str,
) -> Result<AccountChange> {
    let (mut s, rev) = settings(vault)?;
    if rev != base {
        return Ok(AccountChange::ChangedOnDisk);
    }
    let mut account = clean(account)?;
    let at = match old {
        Some(id) => Some(
            s.email_accounts
                .iter()
                .position(|a| a.id == id)
                .ok_or_else(|| invalid(format!("There is no email account \"{id}\".")))?,
        ),
        None => None,
    };
    match at {
        Some(i) => account.id = s.email_accounts[i].id.clone(),
        None => {
            let stem = word(&account.name, '-', "account");
            let mut id = stem.clone();
            let mut n = 2;
            while s.email_accounts.iter().any(|a| a.id == id) {
                id = format!("{stem}-{n}");
                n += 1;
            }
            account.id = id;
        }
    }

    // The keychain first: if it refuses, the vault is unchanged.
    if account.provider.is_some() {
        // A signed-in account has no password: what is given is its own client's secret, and
        // sign-in keeps its token itself.
        if let (Some(client), Some(secret)) = (
            account.client_id.as_deref(),
            password.map(str::trim).filter(|p| !p.is_empty()),
        ) {
            secrets.set(&client_secret_key(client), secret)?;
        }
    }
    let password = password.filter(|_| account.provider.is_none());
    let new_key = key(&account);
    let old_key = at.map(|i| key(&s.email_accounts[i]));
    // Kept exactly as typed: only an empty field means "keep the saved one".
    match password.filter(|p| !p.trim().is_empty()) {
        Some(p) => secrets.set(&new_key, p)?,
        None => {
            if let Some(old_key) = old_key.as_ref().filter(|k| **k != new_key)
                && let Some(p) = secrets.get(old_key)?
            {
                secrets.set(&new_key, &p)?;
            }
        }
    }
    let id = account.id.clone();
    match at {
        Some(i) => {
            // Keys this version doesn't know stay with the account.
            account.extra = std::mem::take(&mut s.email_accounts[i].extra);
            s.email_accounts[i] = account;
        }
        None => s.email_accounts.push(account),
    }
    vault.save(&VaultSettings::path(), &s)?;
    if let Some(old_key) = old_key.filter(|k| *k != new_key)
        && !s.email_accounts.iter().any(|a| key(a) == old_key)
    {
        secrets.delete(&old_key)?;
    }
    Ok(AccountChange::Done {
        id,
        revision: settings(vault)?.1,
    })
}

/// Removes the account and its password (unless another account signs in the same way).
pub fn delete(vault: &Vault, secrets: &dyn Secrets, id: &str, base: &str) -> Result<AccountChange> {
    let (mut s, rev) = settings(vault)?;
    if rev != base {
        return Ok(AccountChange::ChangedOnDisk);
    }
    let Some(i) = s.email_accounts.iter().position(|a| a.id == id) else {
        return Err(invalid(format!("There is no email account \"{id}\".")));
    };
    let gone = s.email_accounts.remove(i);
    // The password first: if the keychain refuses, the account is still there to try again.
    if !s.email_accounts.iter().any(|a| key(a) == key(&gone)) {
        secrets.delete(&key(&gone))?;
    }
    if let Some(client) = gone.client_id.as_deref()
        && !s
            .email_accounts
            .iter()
            .any(|a| a.client_id.as_deref() == Some(client))
    {
        secrets.delete(&client_secret_key(client))?;
    }
    vault.save(&VaultSettings::path(), &s)?;
    Ok(AccountChange::Done {
        id: id.to_owned(),
        revision: settings(vault)?.1,
    })
}

/// The account's From: its own name, else `company`'s, with its address.
pub fn from(account: &EmailAccount, company: Option<&str>) -> String {
    let name = account
        .from_name
        .as_deref()
        .or(company)
        .map(|n| {
            n.replace(['"', '\\', '\r', '\n', '<', '>'], " ")
                .trim()
                .to_owned()
        })
        .filter(|n| !n.is_empty());
    match name {
        Some(n) => format!("\"{n}\" <{}>", account.email),
        None => account.email.clone(),
    }
}

/// A short email to the account's own address, to see the settings work.
pub fn test_email(account: &EmailAccount) -> Outgoing {
    Outgoing {
        from: from(account, None),
        to: vec![account.email.clone()],
        subject: "Test email from Duly".into(),
        text: format!(
            "This is a test from Duly. The account \"{}\" can send email.\n",
            account.name
        ),
        ..Outgoing::default()
    }
}
