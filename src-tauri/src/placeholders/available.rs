//! The placeholders a field can offer (F044's picker): the built-in ones with their examples,
//! then each custom field of the vault's companies and clients, by its key.

use serde::Serialize;

use super::CATALOG;
use super::facts::custom_key;
use crate::model::{Client, CustomField, Identity};
use crate::vault::{Result, Vault};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Placeholder {
    /// What goes between `{{` and `}}`.
    pub key: String,
    /// A value it could have; for a custom field, the first one the vault has.
    pub example: String,
    /// `{{vault}}`: only file paths take it.
    pub file_paths_only: bool,
}

pub fn available(vault: &Vault) -> Result<Vec<Placeholder>> {
    let mut out: Vec<Placeholder> = CATALOG
        .iter()
        .map(|(key, example)| Placeholder {
            key: (*key).to_owned(),
            example: (*example).to_owned(),
            file_paths_only: *key == "vault",
        })
        .collect();
    let mut add = |owner: &str, fields: &[CustomField]| {
        for f in fields {
            let key = format!("{owner}.custom.{}", custom_key(f));
            match out.iter_mut().find(|p| p.key == key) {
                Some(p) if p.example.is_empty() => p.example = f.value.trim().to_owned(),
                Some(_) => {}
                None => out.push(Placeholder {
                    key,
                    example: f.value.trim().to_owned(),
                    file_paths_only: false,
                }),
            }
        }
    };
    for c in crate::identities::list(vault)? {
        if let Ok(p) = Identity::path(&c.slug)
            && let Ok(Some(i)) = vault.load::<Identity>(&p)
        {
            add("identity", &i.custom);
        }
    }
    for c in crate::clients::list(vault)? {
        if let Ok(p) = Client::path(&c.slug)
            && let Ok(Some(cl)) = vault.load::<Client>(&p)
        {
            add("client", &cl.custom);
        }
    }
    Ok(out)
}
