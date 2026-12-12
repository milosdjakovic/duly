//! The price list: list, load and save one service (with its client prices) in the single
//! `services.toml`, delete, a client's prices, and what an invoice line gets from a service.
//! Format: docs/vault-format/service.md. Behaviour: docs/product/behaviour/services.md.
//!
//! All services share one file, so a save checks the whole file's revision and replaces only the
//! entries of the service being saved; everything else (other services, their prices, comments,
//! unknown keys) stays as it is.

use serde::Serialize;

use crate::model::{Client, ClientRate, Identity, Service, ServiceList, TaxFile, VaultSettings};
pub use crate::records::SaveResult;
use crate::records::{revision_of, toml_files, unique, word};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// A service in the list.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ServiceCard {
    pub slug: String,
    pub name: String,
    pub unit: Option<String>,
    /// Minor units of `currency`.
    #[specta(type = Option<f64>)]
    pub rate: Option<i64>,
    pub currency: Option<String>,
    /// How many clients have their own price.
    pub client_prices: u32,
}

/// The list and the revision of the file it came from.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ServiceCards {
    pub cards: Vec<ServiceCard>,
    pub revision: String,
}

/// One service opened for editing, with its client prices.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ServiceFile {
    pub slug: String,
    pub service: Service,
    pub prices: Vec<ClientRate>,
    /// The whole file's revision when it was read.
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum ServiceDeleteResult {
    Deleted,
    /// Nothing changed: these schedules use the service.
    InUse {
        schedules: Vec<String>,
    },
    /// The file changed since it was opened; nothing changed.
    ChangedOnDisk,
}

/// A client's own price, for the client's form.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ClientPrice {
    pub service: String,
    pub service_name: String,
    pub unit: Option<String>,
    #[specta(type = Option<f64>)]
    pub rate: Option<i64>,
    pub currency: Option<String>,
}

/// What an invoice line gets from a service (every value stays editable on the line).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct LineDefaults {
    /// The service's line text, else its name.
    pub description: String,
    pub unit: Option<String>,
    /// The client's own price if there is one, else the service's.
    #[specta(type = Option<f64>)]
    pub rate: Option<i64>,
    pub currency: Option<String>,
    /// The tax code's id (docs/vault-format/tax.md, decision 0020).
    pub tax: Option<String>,
}

fn read(vault: &Vault) -> Result<(ServiceList, String)> {
    Ok(
        match vault.load_with_text::<ServiceList>(&ServiceList::path())? {
            Some((list, text)) => (list, revision_of(Some(&text))),
            None => (ServiceList::default(), revision_of(None)),
        },
    )
}

/// Every service, by name. A file that can't be read is an error: nothing can be listed or saved
/// until it's fixed.
pub fn list(vault: &Vault) -> Result<ServiceCards> {
    let (list, revision) = read(vault)?;
    let mut cards: Vec<ServiceCard> = list
        .services
        .iter()
        .map(|s| ServiceCard {
            slug: s.slug.clone(),
            name: s.name.clone(),
            unit: s.unit.clone(),
            rate: s.rate,
            currency: s.currency.clone(),
            client_prices: list
                .client_rates
                .iter()
                .filter(|r| r.service == s.slug)
                .count() as u32,
        })
        .collect();
    cards.sort_by(|a, b| (a.name.to_lowercase(), &a.slug).cmp(&(b.name.to_lowercase(), &b.slug)));
    Ok(ServiceCards { cards, revision })
}

pub fn load(vault: &Vault, slug: &str) -> Result<ServiceFile> {
    let (list, revision) = read(vault)?;
    let service = list
        .services
        .iter()
        .find(|s| s.slug == slug)
        .cloned()
        .ok_or_else(|| not_found(slug))?;
    Ok(ServiceFile {
        slug: slug.to_owned(),
        prices: list
            .client_rates
            .into_iter()
            .filter(|r| r.service == slug)
            .collect(),
        service,
        revision,
    })
}

/// Saves one service and its client prices. `slug: None` adds a service with an id from its
/// name. `base`: the file's revision when the form opened.
pub fn save(
    vault: &Vault,
    slug: Option<&str>,
    mut service: Service,
    mut prices: Vec<ClientRate>,
    base: &str,
) -> Result<SaveResult> {
    service.name = service.name.trim().to_owned();
    if service.name.is_empty() {
        return Err(VaultError::Invalid {
            path: ServiceList::FILE.into(),
            message: "A service needs a name.".into(),
        });
    }
    let (mut list, revision) = read(vault)?;
    if revision != base {
        return Ok(SaveResult::ChangedOnDisk);
    }
    let slug = match slug {
        Some(slug) => slug.to_owned(),
        None => {
            let taken: Vec<String> = list.services.iter().map(|s| s.slug.clone()).collect();
            unique(&word(&service.name, '-', "service"), &taken, '-')
        }
    };
    service.slug = slug.clone();
    tidy(&mut service);
    match list.services.iter_mut().find(|s| s.slug == slug) {
        Some(existing) => *existing = service,
        None => list.services.push(service),
    }

    // The service's prices replace its old ones where the first of them was.
    let mut seen = std::collections::HashSet::new();
    prices.retain(|p| !p.client.trim().is_empty() && seen.insert(p.client.clone()));
    for p in &mut prices {
        p.service = slug.clone();
        if p.currency.as_deref().is_some_and(|c| c.trim().is_empty()) {
            p.currency = None;
        }
    }
    let at = list
        .client_rates
        .iter()
        .position(|r| r.service == slug)
        .unwrap_or(list.client_rates.len());
    list.client_rates.retain(|r| r.service != slug);
    let at = at.min(list.client_rates.len());
    list.client_rates.splice(at..at, prices);

    vault.save(&ServiceList::path(), &list)?;
    Ok(SaveResult::Saved {
        slug,
        revision: read(vault)?.1,
    })
}

fn tidy(service: &mut Service) {
    for text in [
        &mut service.description,
        &mut service.unit,
        &mut service.currency,
        &mut service.tax,
    ] {
        if let Some(t) = text {
            *t = t.trim().to_owned();
        }
        if text.as_deref().is_some_and(str::is_empty) {
            *text = None;
        }
    }
}

/// Removes a service and its client prices, unless a schedule uses it.
pub fn delete(vault: &Vault, slug: &str, base: &str) -> Result<ServiceDeleteResult> {
    let (mut list, revision) = read(vault)?;
    if revision != base {
        return Ok(ServiceDeleteResult::ChangedOnDisk);
    }
    if !list.services.iter().any(|s| s.slug == slug) {
        return Err(not_found(slug));
    }
    let schedules = schedules_using(vault, slug)?;
    if !schedules.is_empty() {
        return Ok(ServiceDeleteResult::InUse { schedules });
    }
    list.services.retain(|s| s.slug != slug);
    list.client_rates.retain(|r| r.service != slug);
    vault.save(&ServiceList::path(), &list)?;
    Ok(ServiceDeleteResult::Deleted)
}

/// Schedules naming the service (`service = "<id>"` anywhere). One that can't be read counts if
/// it mentions the id.
fn schedules_using(vault: &Vault, slug: &str) -> Result<Vec<String>> {
    fn names(item: &toml_edit::Item, slug: &str) -> bool {
        let table = |t: &dyn toml_edit::TableLike| {
            t.iter()
                .any(|(k, v)| (k == "service" && v.as_str() == Some(slug)) || names(v, slug))
        };
        match item {
            toml_edit::Item::Table(t) => table(t),
            toml_edit::Item::ArrayOfTables(a) => a.iter().any(|t| table(t)),
            toml_edit::Item::Value(toml_edit::Value::InlineTable(t)) => table(t),
            toml_edit::Item::Value(toml_edit::Value::Array(a)) => a
                .iter()
                .filter_map(|v| v.as_inline_table())
                .any(|t| table(t)),
            _ => false,
        }
    }
    let mut out = Vec::new();
    for path in toml_files(vault, &VaultPath::fixed("schedules"))? {
        let Some(text) = vault.store().read(&path)? else {
            continue;
        };
        let hit = match text.parse::<toml_edit::DocumentMut>() {
            Ok(doc) => names(doc.as_item(), slug),
            Err(_) => text.contains(slug),
        };
        if hit {
            out.push(path.to_string());
        }
    }
    Ok(out)
}

/// The client's own prices, by service name.
pub fn client_prices(vault: &Vault, client: &str) -> Result<Vec<ClientPrice>> {
    let (list, _) = read(vault)?;
    let mut out: Vec<ClientPrice> = list
        .client_rates
        .iter()
        .filter(|r| r.client == client)
        .filter_map(|r| {
            let s = list.services.iter().find(|s| s.slug == r.service)?;
            Some(ClientPrice {
                service: s.slug.clone(),
                service_name: s.name.clone(),
                unit: s.unit.clone(),
                rate: r.rate,
                currency: r.currency.clone().or_else(|| s.currency.clone()),
            })
        })
        .collect();
    out.sort_by_key(|p| p.service_name.to_lowercase());
    Ok(out)
}

/// What a line for `client` (none: no client yet) picking `service` gets. The company is the
/// client's, else the vault's default.
pub fn line_defaults(vault: &Vault, service: &str, client: Option<&str>) -> Result<LineDefaults> {
    let (list, _) = read(vault)?;
    let s = list
        .services
        .iter()
        .find(|s| s.slug == service)
        .ok_or_else(|| not_found(service))?;
    let client_file = match client {
        Some(slug) => vault.load::<Client>(&Client::path(slug)?)?,
        None => None,
    };
    let own = client.and_then(|c| {
        list.client_rates
            .iter()
            .find(|r| r.client == c && r.service == service)
    });
    let company_slug = client_file
        .as_ref()
        .and_then(|c| c.identity.clone())
        .or_else(|| {
            vault
                .load::<VaultSettings>(&VaultSettings::path())
                .ok()
                .flatten()
                .and_then(|v| v.default_identity)
        });
    let company = match &company_slug {
        Some(slug) => vault
            .load::<Identity>(&Identity::path(slug)?)
            .ok()
            .flatten(),
        None => None,
    };
    let tax_file = vault.load::<TaxFile>(&TaxFile::path())?.unwrap_or_default();
    let tax = crate::tax::resolve(
        &tax_file,
        &[
            s.tax.as_deref(),
            client_file.as_ref().and_then(|c| c.tax.as_deref()),
            company
                .as_ref()
                .and_then(|c| c.tax_for(client_file.as_ref().and_then(|c| c.country.as_deref()))),
        ],
        client_file.as_ref().and_then(|c| c.country.as_deref()),
        company_slug.as_deref(),
    )
    .map(|c| c.id.clone());

    // A rate and its currency go together: the client's own price in its currency (else the
    // service's), or the service's price. A client price that only names another currency has no
    // amount in it: the rate is typed on the line.
    let (rate, currency) = match own {
        Some(r) if r.rate.is_some() => (r.rate, r.currency.clone().or_else(|| s.currency.clone())),
        Some(r) if r.currency.is_some() && r.currency != s.currency => (None, r.currency.clone()),
        _ => (s.rate, s.currency.clone()),
    };
    // Minor units mean nothing without their currency (decision 0009).
    let rate = rate.filter(|_| currency.is_some());
    Ok(LineDefaults {
        description: s.description.clone().unwrap_or_else(|| s.name.clone()),
        unit: s.unit.clone(),
        rate,
        currency,
        tax,
    })
}

fn not_found(slug: &str) -> VaultError {
    VaultError::NotFound {
        path: format!("{} ({slug})", ServiceList::FILE),
    }
}

#[cfg(test)]
mod tests;
