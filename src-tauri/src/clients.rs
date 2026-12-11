//! The user's clients: list, load, save, delete, and what the form needs to show defaults.
//! Format: docs/vault-format/client.md. Behaviour: docs/product/behaviour/clients.md.
//!
//! Every write goes through [`Vault`]; nothing is written before the user saves. A file that
//! can't be read is listed with its problem and never written.

use serde::Serialize;

use crate::identities;
use crate::model::{Client, Identity, VaultSettings};
pub use crate::records::SaveResult;
use crate::records::{fill_custom_keys, problem, revision, toml_files, unique, word};
use crate::setup::Problem;
use crate::vault::{EntryKind, Result, Vault, VaultError, VaultPath};

/// A client in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ClientCard {
    /// File name without `.toml`; never changes.
    pub slug: String,
    /// The client's name, or the file name when the file can't be read.
    pub name: String,
    pub country: Option<String>,
    /// The client's currency, or else the one of the company that bills them.
    pub currency: Option<String>,
    pub tags: Vec<String>,
    /// Set when the file can't be read; the client can't be opened until it's fixed.
    pub problem: Option<Problem>,
}

/// A client opened for editing.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ClientFile {
    pub slug: String,
    pub client: Client,
    /// Identifies the file's content when it was read; saving checks it hasn't changed since.
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum ClientDeleteResult {
    /// The file is in the vault's trash.
    Deleted,
    /// Nothing changed: invoices, schedules or service rates name the client.
    InUse {
        invoices: u32,
        /// Schedules and services naming the client, as paths in the vault.
        others: Vec<String>,
    },
}

/// What the client form shows besides the client: the companies that can bill it, and the
/// defaults an empty field falls back to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct ClientOptions {
    /// Readable companies, by name.
    pub companies: Vec<CompanyChoice>,
    /// The company a client without `identity` is billed from.
    pub default_company: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct CompanyChoice {
    pub slug: String,
    pub name: String,
    /// ISO 3166 alpha-2: tax presets are offered for it.
    pub country: Option<String>,
    /// The currency a client billed from this company gets when it names none.
    pub currency: Option<String>,
    /// Payment days a client gets when it names none: the company's, else the vault's.
    pub terms_days: Option<u32>,
    /// The company numbers invoices per client: every client needs its own prefix.
    pub per_client: bool,
}

/// Every client file, sorted by name. A file the app can't use (unreadable, or a name that isn't
/// a plain file name) is listed with its problem.
pub fn list(vault: &Vault) -> Result<Vec<ClientCard>> {
    let companies = options(vault)?;
    let company_currency = |identity: Option<&str>| {
        let slug = identity.or(companies.default_company.as_deref())?;
        companies
            .companies
            .iter()
            .find(|c| c.slug == slug)
            .and_then(|c| c.currency.clone())
    };
    let mut cards = Vec::new();
    for (stem, file) in files(vault)? {
        let problem_card = |message: &str| ClientCard {
            name: stem.clone(),
            slug: stem.clone(),
            country: None,
            currency: None,
            tags: Vec::new(),
            problem: Some(problem(file.to_string(), message)),
        };
        let Ok(path) = Client::path(&stem) else {
            cards.push(problem_card(
                "This file name can't be used: rename it with lowercase letters, digits and dashes.",
            ));
            continue;
        };
        match vault.load::<Client>(&path) {
            Ok(Some(client)) => cards.push(ClientCard {
                slug: stem,
                name: client.name,
                country: client.country,
                currency: client
                    .currency
                    .or_else(|| company_currency(client.identity.as_deref())),
                tags: client.tags,
                problem: None,
            }),
            Ok(None) => {} // deleted meanwhile
            Err(e) => cards.push(problem_card(&e.to_string())),
        }
    }
    cards.sort_by(|a, b| (a.name.to_lowercase(), &a.slug).cmp(&(b.name.to_lowercase(), &b.slug)));
    Ok(cards)
}

pub fn load(vault: &Vault, slug: &str) -> Result<ClientFile> {
    let path = Client::path(slug)?;
    // One read: the revision belongs to exactly the text the form shows.
    let (client, text) =
        vault
            .load_with_text::<Client>(&path)?
            .ok_or_else(|| VaultError::NotFound {
                path: path.to_string(),
            })?;
    Ok(ClientFile {
        slug: slug.to_owned(),
        client,
        revision: revision(&text),
    })
}

/// Saves a client. `slug: None` creates one, in a new file named after `client.name`. `base`: the
/// revision the edit started from; `None` saves over whatever is on disk (the user chose to).
pub fn save(
    vault: &Vault,
    slug: Option<&str>,
    mut client: Client,
    base: Option<&str>,
) -> Result<SaveResult> {
    tidy(&mut client);
    if client.name.is_empty() {
        return Err(VaultError::Invalid {
            path: Client::ROOT.into(),
            message: "A client needs a name.".into(),
        });
    }
    let slug = match slug {
        Some(slug) => slug.to_owned(),
        None => {
            let mut taken: Vec<String> = files(vault)?.into_iter().map(|(s, _)| s).collect();
            loop {
                let candidate = slug_for(&client.name, &taken);
                // Case-insensitive file systems: `Example.toml` is `example.toml`.
                if vault.store().exists(&Client::path(&candidate)?) {
                    taken.push(candidate);
                } else {
                    break candidate;
                }
            }
        }
    };
    let path = Client::path(&slug)?;

    if let Some(base) = base {
        let current = vault.store().read(&path)?;
        if current.map(|t| revision(&t)).as_deref() != Some(base) {
            return Ok(SaveResult::ChangedOnDisk);
        }
    }
    fill_custom_keys(&mut client.custom);
    vault.save(&path, &client)?;

    let text = vault.store().read(&path)?.unwrap_or_default();
    Ok(SaveResult::Saved {
        slug,
        revision: revision(&text),
    })
}

/// Trims what the user typed and leaves out what's empty, so the file only has what was filled in.
fn tidy(client: &mut Client) {
    fn clean(list: &mut Vec<String>) {
        for item in list.iter_mut() {
            *item = item.trim().to_owned();
        }
        let mut seen = std::collections::HashSet::new();
        list.retain(|i| !i.is_empty() && seen.insert(i.clone()));
    }
    client.name = client.name.trim().to_owned();
    clean(&mut client.tags);
    clean(&mut client.address);
    if let Some(contacts) = &mut client.contacts {
        clean(&mut contacts.to);
        clean(&mut contacts.cc);
        clean(&mut contacts.bcc);
    }
    if client
        .contacts
        .as_ref()
        .is_some_and(|c| *c == Default::default())
    {
        client.contacts = None;
    }
}

/// Moves the client's file to the trash, unless an invoice names it.
pub fn delete(vault: &Vault, slug: &str) -> Result<ClientDeleteResult> {
    let path = Client::path(slug)?;
    if !vault.store().exists(&path) {
        return Err(VaultError::NotFound {
            path: path.to_string(),
        });
    }
    let invoices = naming(vault, "invoices", slug)?.len() as u32;
    let mut others = naming(vault, "schedules", slug)?;
    others.extend(naming(vault, "services", slug)?);
    let others: Vec<String> = others.iter().map(ToString::to_string).collect();
    if invoices > 0 || !others.is_empty() {
        return Ok(ClientDeleteResult::InUse { invoices, others });
    }
    vault.store().trash(&path)?;
    Ok(ClientDeleteResult::Deleted)
}

pub fn options(vault: &Vault) -> Result<ClientOptions> {
    let settings = vault
        .load::<VaultSettings>(&VaultSettings::path())
        .ok()
        .flatten()
        .unwrap_or_default();
    let vault_days = settings.terms.as_ref().and_then(|t| t.days);
    let mut companies = Vec::new();
    for card in identities::list(vault)? {
        if card.problem.is_some() {
            continue;
        }
        let Ok(Some(identity)) = vault.load::<Identity>(&Identity::path(&card.slug)?) else {
            continue;
        };
        companies.push(CompanyChoice {
            slug: card.slug,
            name: card.name,
            country: identity.country,
            currency: identity.default_currency,
            terms_days: identity.terms.as_ref().and_then(|t| t.days).or(vault_days),
            per_client: identity.numbering.as_ref().and_then(|n| n.scope.as_deref())
                == Some("client"),
        });
    }
    Ok(ClientOptions {
        companies,
        default_company: settings.default_identity,
    })
}

/// A file name for a new client: ASCII letters, digits and dashes, unique among `taken`
/// (case ignored, as on most Mac and Windows disks).
pub fn slug_for(name: &str, taken: &[String]) -> String {
    unique(&word(name, '-', "client"), taken, '-')
}

/// `(file name without .toml, path)` of every `.toml` file directly in `clients/`.
fn files(vault: &Vault) -> Result<Vec<(String, VaultPath)>> {
    Ok(vault
        .store()
        .list(&VaultPath::fixed(Client::ROOT))?
        .into_iter()
        .filter(|e| e.kind == EntryKind::File)
        .filter_map(|e| {
            let stem = e.path.file_name()?.strip_suffix(".toml")?.to_owned();
            Some((stem, e.path))
        })
        .collect())
}

/// Files under `dir` naming the client: a `client` key anywhere (an invoice's or a schedule's
/// own, a service's `[[client_rates]]`). One that can't be read counts if it mentions the
/// client's file name: better refuse than leave a record pointing at nothing.
fn naming(vault: &Vault, dir: &'static str, slug: &str) -> Result<Vec<VaultPath>> {
    fn names(item: &toml_edit::Item, slug: &str) -> bool {
        match item {
            toml_edit::Item::Table(t) => t
                .iter()
                .any(|(k, v)| (k == "client" && v.as_str() == Some(slug)) || names(v, slug)),
            toml_edit::Item::ArrayOfTables(a) => a.iter().any(|t| {
                t.iter()
                    .any(|(k, v)| (k == "client" && v.as_str() == Some(slug)) || names(v, slug))
            }),
            toml_edit::Item::Value(toml_edit::Value::InlineTable(t)) => t
                .iter()
                .any(|(k, v)| k == "client" && v.as_str() == Some(slug)),
            toml_edit::Item::Value(toml_edit::Value::Array(a)) => a.iter().any(|v| {
                v.as_inline_table()
                    .is_some_and(|t| t.get("client").and_then(|c| c.as_str()) == Some(slug))
            }),
            _ => false,
        }
    }
    let mut out = Vec::new();
    for path in toml_files(vault, &VaultPath::fixed(dir))? {
        let Some(text) = vault.store().read(&path)? else {
            continue;
        };
        let hit = match text.parse::<toml_edit::DocumentMut>() {
            Ok(doc) => names(doc.as_item(), slug),
            Err(_) => text.contains(slug),
        };
        if hit {
            out.push(path);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
