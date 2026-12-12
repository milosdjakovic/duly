//! Blocks: reusable invoice content (`blocks/<slug>.toml`), and the format-2 step that turns
//! v1 note groups into blocks. Format: docs/vault-format/blocks.md, decision 0015. Behaviour:
//! docs/product/behaviour/invoicing.md.

use serde::Serialize;

use crate::model::{Block, BlockField, BlockWhen, Client, CountryGroups, VaultSettings};
pub use crate::records::SaveResult;
use crate::records::{problem, revision, toml_files, unique, word};
use crate::setup::Problem;
use crate::vault::{EntryKind, Result, Vault, VaultError, VaultPath};

/// `source` of a block copied from a preset, until the user says who asked for it.
pub const PRESET_SOURCE: &str = "preset";

/// A block in the list. `block` is none when the file can't be read.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct BlockCard {
    pub slug: String,
    pub block: Option<Block>,
    pub problem: Option<Problem>,
}

/// A block opened for editing.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct BlockFile {
    pub slug: String,
    pub block: Block,
    /// Identifies the file's content when it was read; saving checks it hasn't changed since.
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum BlockDeleteResult {
    /// The file is in the vault's trash.
    Deleted,
    /// Nothing changed: these files name the block.
    InUse { paths: Vec<String> },
}

/// A starting point the user can copy into `blocks/`.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct BlockPreset {
    /// The file name it gets (made unique when taken).
    pub slug: String,
    pub block: Block,
}

/// What a new invoice is for, as far as block rules go.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InvoiceFacts<'a> {
    /// The billing company's slug.
    pub identity: Option<&'a str>,
    /// The client's slug, and the client.
    pub client: Option<(&'a str, &'a Client)>,
    pub currency: Option<&'a str>,
    /// The invoice's own tags (the client's count too).
    pub tags: &'a [String],
    /// `invoice` or `credit_note`; none = invoice.
    pub kind: Option<&'a str>,
    /// Blocks the schedule lists, and the automatic ones it leaves out.
    pub add: &'a [String],
    pub exclude: &'a [String],
}

/// Why a block is on a new invoice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// Automatic, and its rules match.
    Auto,
    /// The client or schedule lists it.
    Listed,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ChosenBlock {
    pub slug: String,
    pub block: Block,
    pub reason: Reason,
}

/// The blocks a new invoice gets, in print order, and the listed ones that don't exist.
#[derive(Debug, Clone, Default, PartialEq, Serialize, specta::Type)]
pub struct Chosen {
    pub blocks: Vec<ChosenBlock>,
    pub missing: Vec<String>,
}

/// Every block, in print order (placement, then `order`, then title). A file the app can't use
/// is listed with its problem.
pub fn list(vault: &Vault) -> Result<Vec<BlockCard>> {
    let mut cards = Vec::new();
    for slug in slugs(vault)? {
        let card = |block, message: Option<String>| BlockCard {
            slug: slug.clone(),
            block,
            problem: message.map(|m| problem(format!("{}/{slug}.toml", Block::ROOT), &m)),
        };
        let Ok(path) = Block::path(&slug) else {
            cards.push(card(
                None,
                Some("This file name can't be used: rename it with lowercase letters, digits and dashes.".into()),
            ));
            continue;
        };
        match vault.load::<Block>(&path) {
            Ok(Some(block)) => cards.push(card(Some(block), None)),
            Ok(None) => {}
            Err(e) => cards.push(card(None, Some(e.to_string()))),
        }
    }
    cards.sort_by(|a, b| match (&a.block, &b.block) {
        (Some(x), Some(y)) => print_order(x, &a.slug).cmp(&print_order(y, &b.slug)),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.slug.cmp(&b.slug),
    });
    Ok(cards)
}

fn print_order(block: &Block, slug: &str) -> (usize, i32, String, String) {
    (
        block.rank(),
        block.order.unwrap_or(0),
        block.title.to_lowercase(),
        slug.to_owned(),
    )
}

pub fn load(vault: &Vault, slug: &str) -> Result<BlockFile> {
    let path = Block::path(slug)?;
    let (block, text) =
        vault
            .load_with_text::<Block>(&path)?
            .ok_or_else(|| VaultError::NotFound {
                path: path.to_string(),
            })?;
    Ok(BlockFile {
        slug: slug.to_owned(),
        block,
        revision: revision(&text),
    })
}

/// Saves a block. `slug: None` creates one, named after its title. `base`: the revision the edit
/// started from; `None` saves over whatever is on disk (the user chose to).
pub fn save(
    vault: &Vault,
    slug: Option<&str>,
    mut block: Block,
    base: Option<&str>,
) -> Result<SaveResult> {
    tidy(&mut block);
    if block.title.is_empty() {
        return Err(VaultError::Invalid {
            path: Block::ROOT.into(),
            message: "A block needs a title.".into(),
        });
    }
    let slug = match slug {
        Some(slug) => slug.to_owned(),
        None => {
            let mut taken = slugs(vault)?;
            loop {
                let candidate = unique(&word(&block.title, '-', "block"), &taken, '-');
                if vault.store().exists(&Block::path(&candidate)?) {
                    taken.push(candidate);
                } else {
                    break candidate;
                }
            }
        }
    };
    let path = Block::path(&slug)?;
    if let Some(base) = base {
        let current = vault.store().read(&path)?;
        if current.map(|t| revision(&t)).as_deref() != Some(base) {
            return Ok(SaveResult::ChangedOnDisk);
        }
    }
    vault.save(&path, &block)?;
    let text = vault.store().read(&path)?.unwrap_or_default();
    Ok(SaveResult::Saved {
        slug,
        revision: revision(&text),
    })
}

/// Trims what was typed, drops empty values and gives new fields a key. Text keeps its inner
/// line breaks.
fn tidy(block: &mut Block) {
    fn clean(value: &mut Option<String>, trim_all: bool) {
        if let Some(v) = value {
            *v = if trim_all {
                v.trim().to_owned()
            } else {
                v.trim_end().to_owned()
            };
        }
        if value.as_deref().is_some_and(str::is_empty) {
            *value = None;
        }
    }
    block.title = block.title.trim().to_owned();
    clean(&mut block.heading, true);
    clean(&mut block.text, false);
    clean(&mut block.source, true);
    clean(&mut block.placement, true);
    block
        .fields
        .retain(|f| !(f.label.trim().is_empty() && f.value.trim().is_empty()));
    let mut keys: Vec<String> = block.fields.iter().filter_map(|f| f.key.clone()).collect();
    for field in &mut block.fields {
        field.label = field.label.trim().to_owned();
        if field.key.as_deref().is_none_or(|k| k.trim().is_empty()) {
            let key = unique(&word(&field.label, '_', "field"), &keys, '_');
            keys.push(key.clone());
            field.key = Some(key);
        }
    }
    if let Some(when) = &mut block.when {
        let upper = |list: &mut Vec<String>| {
            for c in list.iter_mut() {
                *c = c.trim().to_uppercase();
            }
            list.retain(|c| !c.is_empty());
        };
        upper(&mut when.countries);
        upper(&mut when.not_countries);
        upper(&mut when.currencies);
        for list in [
            &mut when.country_groups,
            &mut when.identities,
            &mut when.clients,
            &mut when.tags,
            &mut when.kinds,
        ] {
            for c in list.iter_mut() {
                *c = c.trim().to_owned();
            }
            list.retain(|c| !c.is_empty());
        }
        if *when == BlockWhen::default() {
            block.when = None;
        }
    }
}

/// Moves the block's file to the trash, unless a client or schedule lists it.
pub fn delete(vault: &Vault, slug: &str) -> Result<BlockDeleteResult> {
    let path = Block::path(slug)?;
    if !vault.store().exists(&path) {
        return Err(VaultError::NotFound {
            path: path.to_string(),
        });
    }
    let paths = uses(vault, slug)?;
    if !paths.is_empty() {
        return Ok(BlockDeleteResult::InUse { paths });
    }
    vault.store().trash(&path)?;
    Ok(BlockDeleteResult::Deleted)
}

/// Clients and schedules naming the block in `blocks` or `exclude_blocks`, as paths in the vault.
/// A file that can't be read counts if it mentions the slug.
pub fn uses(vault: &Vault, slug: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for dir in [Client::ROOT, "schedules"] {
        for path in toml_files(vault, &VaultPath::fixed(dir))? {
            let Some(text) = vault.store().read(&path)? else {
                continue;
            };
            let hit = match text.parse::<toml_edit::DocumentMut>() {
                Ok(doc) => ["blocks", "exclude_blocks"].iter().any(|key| {
                    doc.get(key)
                        .and_then(|v| v.as_array())
                        .is_some_and(|a| a.iter().any(|v| v.as_str() == Some(slug)))
                }),
                Err(_) => text.contains(slug),
            };
            if hit {
                out.push(path.to_string());
            }
        }
    }
    Ok(out)
}

/// Starting points for any country, copied (never linked) when the user picks one.
pub fn presets() -> Vec<BlockPreset> {
    let block = |title: &str, placement: &str, text: &str| Block {
        title: title.into(),
        placement: Some(placement.into()),
        text: Some(text.into()),
        source: Some(PRESET_SOURCE.into()),
        ..Block::default()
    };
    vec![
        BlockPreset {
            slug: "payment-reference".into(),
            block: block(
                "Payment reference",
                "payment",
                "Please quote {{invoice.number}} as the payment reference.",
            ),
        },
        BlockPreset {
            slug: "purpose-code".into(),
            block: Block {
                fields: vec![BlockField {
                    key: Some("purpose_code".into()),
                    label: "Purpose code".into(),
                    value: String::new(),
                    ..BlockField::default()
                }],
                ..block(
                    "Payment purpose code",
                    "payment",
                    "For payments from abroad, please use this purpose code.",
                )
            },
        },
        BlockPreset {
            slug: "thank-you".into(),
            block: block("Thank you", "footer", "Thank you for your business."),
        },
    ]
}

/// The blocks a new invoice gets: every automatic block whose rules match, plus the ones the
/// client and schedule list, minus the ones either leaves out (leaving out wins); in print order.
#[allow(dead_code)] // F009
pub fn chosen(vault: &Vault, facts: &InvoiceFacts) -> Result<Chosen> {
    let groups = country_groups(vault);
    let mut all = Vec::new();
    for card in list(vault)? {
        if let Some(block) = card.block {
            all.push((card.slug, block));
        }
    }
    Ok(choose(&all, &groups, facts))
}

/// [`chosen`] on blocks already read.
pub fn choose(all: &[(String, Block)], groups: &CountryGroups, facts: &InvoiceFacts) -> Chosen {
    let client = facts.client.map(|(_, c)| c);
    let listed: Vec<&String> = client
        .map(|c| c.blocks.iter())
        .into_iter()
        .flatten()
        .chain(facts.add)
        .collect();
    let excluded = |slug: &str| {
        client.is_some_and(|c| c.exclude_blocks.iter().any(|s| s == slug))
            || facts.exclude.iter().any(|s| s == slug)
    };
    let mut out = Chosen::default();
    for (slug, block) in all {
        let reason = if excluded(slug) {
            continue;
        } else if listed.contains(&slug) {
            Reason::Listed
        } else if block.is_auto()
            && block
                .when
                .as_ref()
                .is_none_or(|w| matches(w, groups, facts))
        {
            Reason::Auto
        } else {
            continue;
        };
        out.blocks.push(ChosenBlock {
            slug: slug.clone(),
            block: block.clone(),
            reason,
        });
    }
    out.blocks.sort_by_key(|b| print_order(&b.block, &b.slug));
    for slug in listed {
        if !all.iter().any(|(s, _)| s == slug) && !out.missing.contains(slug) {
            out.missing.push(slug.clone());
        }
    }
    out
}

/// Whether an automatic block's rules match the invoice. Every list given must match; a rule
/// key the app doesn't know makes it never match (the app can't tell).
pub fn matches(when: &BlockWhen, groups: &CountryGroups, facts: &InvoiceFacts) -> bool {
    let client = facts.client.map(|(_, c)| c);
    let country = client.and_then(|c| c.country.as_deref());
    let has = |list: &[String], v: Option<&str>| {
        v.is_some_and(|v| list.iter().any(|x| x.eq_ignore_ascii_case(v)))
    };
    let in_groups = || {
        when.country_groups
            .iter()
            .any(|g| groups.get(g).is_some_and(|members| has(members, country)))
    };
    let tags = || {
        client
            .map(|c| c.tags.iter())
            .into_iter()
            .flatten()
            .chain(facts.tags)
            .any(|t| when.tags.iter().any(|w| w.eq_ignore_ascii_case(t)))
    };
    when.extra.is_empty()
        && (when.country_groups.is_empty() || in_groups())
        && (when.countries.is_empty() || has(&when.countries, country))
        && !has(&when.not_countries, country)
        && (when.currencies.is_empty() || has(&when.currencies, facts.currency))
        && (when.identities.is_empty() || has(&when.identities, facts.identity))
        && (when.clients.is_empty() || has(&when.clients, facts.client.map(|(s, _)| s)))
        && (when.tags.is_empty() || tags())
        && (when.kinds.is_empty() || has(&when.kinds, Some(facts.kind.unwrap_or("invoice"))))
}

/// The vault's country groups; none when `vault.toml` can't be read.
pub fn country_groups(vault: &Vault) -> CountryGroups {
    vault
        .load::<VaultSettings>(&VaultSettings::path())
        .ok()
        .flatten()
        .map(|s| s.country_groups)
        .unwrap_or_default()
}

/// Format 2's open step (see `vault/migrations/v1_to_v2.rs`): each v1 note group with a note
/// becomes an automatic block for its country group, placed after the lines. A client with its
/// own note in that group leaves the block out, as its note replaced the group's in v1. Then
/// `note_groups` leaves `vault.toml`. Safe to run again: a block with the same content is reused.
/// Returns the slugs of the blocks it wrote.
pub fn adopt_note_groups(vault: &Vault) -> Result<Vec<String>> {
    let path = VaultSettings::path();
    let Some(mut settings) = vault.load::<VaultSettings>(&path)? else {
        return Ok(Vec::new());
    };
    let Some(groups) = settings.extra.0.get("note_groups").cloned() else {
        return Ok(Vec::new());
    };
    let groups = match groups {
        toml::Value::Array(items) => items,
        _ => Vec::new(),
    };

    let mut taken = slugs(vault)?;
    let mut written = Vec::new();
    // (block slug, countries of its group)
    let mut adopted: Vec<(String, Vec<String>)> = Vec::new();
    for group in groups {
        let Some(name) = group.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        let note = group.get("note").and_then(|n| n.as_str()).unwrap_or("");
        if note.trim().is_empty() {
            continue;
        }
        let block = Block {
            title: format!("Note for {name}"),
            placement: Some("after_lines".into()),
            auto: Some(true),
            text: Some(note.to_owned()),
            source: Some("note group in format 1".into()),
            when: Some(BlockWhen {
                country_groups: vec![name.to_owned()],
                ..BlockWhen::default()
            }),
            ..Block::default()
        };
        let base = format!("{}-note", word(name, '-', "group"));
        let same = taken.iter().find(|slug| {
            slug.starts_with(&base)
                && Block::path(slug)
                    .ok()
                    .and_then(|p| vault.load::<Block>(&p).ok().flatten())
                    .is_some_and(|b| b.text == block.text && b.when == block.when)
        });
        let slug = match same {
            Some(slug) => slug.clone(),
            None => {
                let slug = unique(&base, &taken, '-');
                vault.save(&Block::path(&slug)?, &block)?;
                taken.push(slug.clone());
                written.push(slug.clone());
                slug
            }
        };
        let countries = settings
            .country_groups
            .get(name)
            .cloned()
            .unwrap_or_default();
        adopted.push((slug, countries));
    }

    // A client that can't be read keeps its file as it is, and `note_groups` stays until it can
    // be: its own note may have to leave a block out.
    let mut unreadable = Vec::new();
    for file in toml_files(vault, &VaultPath::fixed(Client::ROOT))? {
        let mut client = match vault.load::<Client>(&file) {
            Ok(Some(client)) => client,
            Ok(None) => continue,
            Err(_) => {
                unreadable.push(file.to_string());
                continue;
            }
        };
        if client.notes.as_deref().is_none_or(|n| n.trim().is_empty()) {
            continue;
        }
        let country = client.country.clone().unwrap_or_default();
        let mut changed = false;
        for (slug, countries) in &adopted {
            let in_group = countries.iter().any(|c| c.eq_ignore_ascii_case(&country));
            if in_group && !client.exclude_blocks.contains(slug) {
                client.exclude_blocks.push(slug.clone());
                changed = true;
            }
        }
        if changed {
            vault.save(&file, &client)?;
        }
    }

    if !unreadable.is_empty() {
        return Err(VaultError::Invalid {
            path: unreadable.join(", "),
            message: "the app can't read this client yet; once it's fixed, its notes for country groups become blocks the next time the vault opens".into(),
        });
    }
    settings.extra.0.remove("note_groups");
    vault.save(&path, &settings)?;
    Ok(written)
}

/// File names (without `.toml`) of every block.
pub fn slugs(vault: &Vault) -> Result<Vec<String>> {
    Ok(vault
        .store()
        .list(&VaultPath::fixed(Block::ROOT))?
        .into_iter()
        .filter(|e| e.kind == EntryKind::File)
        .filter_map(|e| Some(e.path.file_name()?.strip_suffix(".toml")?.to_owned()))
        .collect())
}

/// `[country_groups]` of `vault.toml`, opened for editing.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct GroupsState {
    pub groups: CountryGroups,
    /// Revision of `vault.toml` when read.
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum GroupChange {
    Done {
        revision: String,
    },
    /// Nothing changed: these blocks name the group.
    InUse {
        paths: Vec<String>,
    },
    /// `vault.toml` changed since it was read; nothing changed.
    ChangedOnDisk,
}

/// A country group the user can add with one click.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct GroupPreset {
    pub name: String,
    pub label: String,
    pub countries: Vec<String>,
}

pub fn load_groups(vault: &Vault) -> Result<GroupsState> {
    let (settings, text) = vault
        .load_with_text::<VaultSettings>(&VaultSettings::path())?
        .unwrap_or_default();
    Ok(GroupsState {
        groups: settings.country_groups,
        revision: revision(&text),
    })
}

/// Adds or replaces the group `name`. A name is lowercase letters, digits, `-` and `_`; countries
/// are ISO 3166 alpha-2 codes, upper-cased, each once.
pub fn save_group(
    vault: &Vault,
    name: &str,
    countries: Vec<String>,
    base: &str,
) -> Result<GroupChange> {
    let name = name.trim();
    let invalid = |message: &str| VaultError::Invalid {
        path: VaultSettings::path().to_string(),
        message: message.into(),
    };
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(invalid(
            "A group's name is lowercase letters, digits and dashes, like eu or west-balkans.",
        ));
    }
    let mut clean: Vec<String> = Vec::new();
    for c in countries {
        let c = c.trim().to_uppercase();
        if c.is_empty() || clean.contains(&c) {
            continue;
        }
        if c.len() != 2 || !c.chars().all(|x| x.is_ascii_uppercase()) {
            return Err(invalid(&format!(
                "\"{c}\" isn't a country code: use two letters, like DE."
            )));
        }
        clean.push(c);
    }
    change_groups(vault, base, |groups| {
        groups.insert(name.to_owned(), clean);
    })
}

/// Removes the group, unless a block's rules name it.
pub fn delete_group(vault: &Vault, name: &str, base: &str) -> Result<GroupChange> {
    let mut paths = Vec::new();
    for card in list(vault)? {
        let path = format!("{}/{}.toml", Block::ROOT, card.slug);
        let names = match &card.block {
            Some(b) => b
                .when
                .as_ref()
                .is_some_and(|w| w.country_groups.iter().any(|g| g == name)),
            None => vault
                .store()
                .read(&VaultPath::new(&path)?)?
                .is_some_and(|t| t.contains(name)),
        };
        if names {
            paths.push(path);
        }
    }
    if !paths.is_empty() {
        return Ok(GroupChange::InUse { paths });
    }
    change_groups(vault, base, |groups| {
        groups.remove(name);
    })
}

fn change_groups(
    vault: &Vault,
    base: &str,
    change: impl FnOnce(&mut CountryGroups),
) -> Result<GroupChange> {
    let path = VaultSettings::path();
    let Some((mut settings, text)) = vault.load_with_text::<VaultSettings>(&path)? else {
        return Ok(GroupChange::ChangedOnDisk);
    };
    if revision(&text) != base {
        return Ok(GroupChange::ChangedOnDisk);
    }
    change(&mut settings.country_groups);
    vault.save(&path, &settings)?;
    Ok(GroupChange::Done {
        revision: revision(&vault.store().read(&path)?.unwrap_or_default()),
    })
}

/// EU member states (2026). A starting point: the user edits the copy.
pub fn group_presets() -> Vec<GroupPreset> {
    let eu = "AT BE BG HR CY CZ DK EE FI FR DE GR HU IE IT LV LT LU MT NL PL PT RO SK SI ES SE";
    vec![GroupPreset {
        name: "eu".into(),
        label: "EU member states".into(),
        countries: eu.split(' ').map(str::to_owned).collect(),
    }]
}

/// A block as the client form shows it.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ClientBlock {
    pub slug: String,
    pub title: String,
    pub auto: bool,
    /// Automatic, and its rules match this client's invoices (with the client's own details:
    /// a rule on the invoice's tags or kind may still differ per invoice).
    pub applies: bool,
}

/// Every readable block, and whether it is automatic for `client` (as edited, maybe unsaved).
pub fn for_client(vault: &Vault, slug: Option<&str>, client: &Client) -> Result<Vec<ClientBlock>> {
    let options = crate::clients::options(vault)?;
    let identity = client
        .identity
        .as_deref()
        .or(options.default_company.as_deref());
    let currency = client.currency.as_deref().or_else(|| {
        options
            .companies
            .iter()
            .find(|c| Some(c.slug.as_str()) == identity)
            .and_then(|c| c.currency.as_deref())
    });
    let groups = country_groups(vault);
    let facts = InvoiceFacts {
        identity,
        client: Some((slug.unwrap_or(""), client)),
        currency,
        ..InvoiceFacts::default()
    };
    Ok(list(vault)?
        .into_iter()
        .filter_map(|card| {
            let block = card.block?;
            let applies = block.is_auto()
                && block
                    .when
                    .as_ref()
                    .is_none_or(|w| matches(w, &groups, &facts));
            Some(ClientBlock {
                slug: card.slug,
                title: block.title.clone(),
                auto: block.is_auto(),
                applies,
            })
        })
        .collect())
}

#[cfg(test)]
mod tests;
