//! The user's companies (identities): list, load, save, default, delete, images.
//! Format: docs/vault-format/identity.md. Behaviour: docs/product/behaviour/companies.md.
//!
//! Every write goes through [`Vault`]; nothing is written before the user saves. A file that
//! can't be read is listed with its problem and never written.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::{Identity, VaultSettings};
pub use crate::records::SaveResult;
use crate::records::{fill_custom_keys, problem, revision, toml_files, unique, word};
use crate::setup::Problem;
use crate::vault::{EntryKind, Result, Vault, VaultError, VaultPath};

/// A company in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct CompanyCard {
    /// Folder name; never changes.
    pub slug: String,
    /// The company's name, or the folder name when the file can't be read.
    pub name: String,
    pub display_name: Option<String>,
    pub is_default: bool,
    /// Set when `identity.toml` can't be read; the company can't be opened until it's fixed.
    pub problem: Option<Problem>,
}

/// A company opened for editing.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct CompanyFile {
    pub slug: String,
    pub identity: Identity,
    /// Identifies the file's content when it was read; saving checks it hasn't changed since.
    pub revision: String,
    pub is_default: bool,
}

/// What to do with the logo or the signature image when saving.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ImageChange {
    #[default]
    Keep,
    Remove,
    /// Copy this file (anywhere on the computer) into the company's folder.
    Replace {
        source: String,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, specta::Type)]
pub struct ImageChanges {
    #[serde(default)]
    pub logo: ImageChange,
    #[serde(default)]
    pub signature: ImageChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum DeleteResult {
    /// The folder is in the vault's trash.
    Deleted,
    /// Nothing changed: these still refer to the company.
    InUse { clients: Vec<String>, invoices: u32 },
}

/// Images larger than this are refused (a logo doesn't need more).
pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

/// Every company folder with an `identity.toml`, sorted by name. A folder the app can't use
/// (unreadable file, or a name that isn't a plain slug) is listed with its problem.
pub fn list(vault: &Vault) -> Result<Vec<CompanyCard>> {
    let default = default_slug(vault);
    let root = VaultPath::fixed(Identity::ROOT);
    let mut cards = Vec::new();
    for slug in folders(vault)? {
        let is_default = default.as_deref() == Some(slug.as_str());
        let problem_card = |path: String, message: String| CompanyCard {
            is_default,
            name: slug.clone(),
            display_name: None,
            slug: slug.clone(),
            problem: Some(problem(path, &message)),
        };
        let Ok(path) = Identity::path(&slug) else {
            // Not a usable folder name; listed only if it holds a company file.
            let file = root.join(&slug).and_then(|f| f.join("identity.toml"));
            if file.is_ok_and(|f| vault.store().exists(&f)) {
                cards.push(problem_card(
                    format!("{}/{slug}", Identity::ROOT),
                    "This folder name can't be used: rename it with lowercase letters, digits and dashes."
                        .into(),
                ));
            }
            continue;
        };
        if !vault.store().exists(&path) {
            continue;
        }
        let card = match vault.load::<Identity>(&path) {
            Ok(Some(identity)) => CompanyCard {
                is_default,
                name: identity.name,
                display_name: identity.display_name,
                slug,
                problem: None,
            },
            Ok(None) => continue, // deleted meanwhile
            Err(e) => problem_card(path.to_string(), e.to_string()),
        };
        cards.push(card);
    }
    cards.sort_by(|a, b| (a.name.to_lowercase(), &a.slug).cmp(&(b.name.to_lowercase(), &b.slug)));
    Ok(cards)
}

pub fn load(vault: &Vault, slug: &str) -> Result<CompanyFile> {
    let path = Identity::path(slug)?;
    // One read: the revision belongs to exactly the text the form shows.
    let (identity, text) =
        vault
            .load_with_text::<Identity>(&path)?
            .ok_or_else(|| VaultError::NotFound {
                path: path.to_string(),
            })?;
    Ok(CompanyFile {
        is_default: default_slug(vault).as_deref() == Some(slug),
        slug: slug.to_owned(),
        identity,
        revision: revision(&text),
    })
}

/// Saves a company. `slug: None` creates one (its folder is named after `identity.name`, and is
/// always a new folder); the first company becomes the default. `base`: the revision the edit
/// started from; `None` saves over whatever is on disk (the user chose to overwrite).
///
/// Order, so a failure halfway loses nothing: check everything, write the new images, write the
/// company file, then move replaced images to the trash.
pub fn save(
    vault: &Vault,
    slug: Option<&str>,
    mut identity: Identity,
    base: Option<&str>,
    images: &ImageChanges,
) -> Result<SaveResult> {
    let name = identity.name.trim().to_owned();
    if name.is_empty() {
        return Err(VaultError::Invalid {
            path: Identity::ROOT.into(),
            message: "A company needs a name.".into(),
        });
    }
    identity.name = name;

    let (slug, default) = match slug {
        Some(slug) => (slug.to_owned(), None),
        None => {
            // Read before writing anything: a broken vault.toml stops the add, not halfway.
            let settings = vault
                .load::<VaultSettings>(&VaultSettings::path())?
                .unwrap_or_default();
            let mut taken = folders(vault)?;
            let slug = loop {
                let candidate = slug_for(&identity.name, &taken);
                // Case-insensitive file systems: `Acme/` is `acme/`. Never merge into a folder.
                if vault.store().exists(&Identity::folder(&candidate)?) {
                    taken.push(candidate);
                } else {
                    break candidate;
                }
            };
            (slug, Some(settings.default_identity))
        }
    };
    let path = Identity::path(&slug)?;
    let folder = Identity::folder(&slug)?;

    if let Some(base) = base {
        let current = vault.store().read(&path)?;
        if current.map(|t| revision(&t)).as_deref() != Some(base) {
            return Ok(SaveResult::ChangedOnDisk);
        }
    }
    // Refuses an unreadable or newer file before anything is touched.
    let on_disk = vault.load::<Identity>(&path)?;
    fill_keys(&mut identity);

    // Read and check every new image before writing anything.
    let logo = prepare(&images.logo)?;
    let signature = prepare(&images.signature)?;
    let old_logo = on_disk.as_ref().and_then(|i| i.logo.clone());
    let old_signature = on_disk.as_ref().and_then(|i| i.signature.clone());

    let mut stale = Vec::new();
    stale.extend(apply(
        vault,
        &folder,
        "logo",
        &images.logo,
        logo,
        old_logo,
        &mut identity.logo,
    )?);
    stale.extend(apply(
        vault,
        &folder,
        "signature",
        &images.signature,
        signature,
        old_signature,
        &mut identity.signature,
    )?);

    vault.save(&path, &identity)?;
    for old in stale {
        if vault.store().exists(&old) {
            vault.store().trash(&old)?;
        }
    }

    if let Some(default) = default {
        let taken = default
            .and_then(|d| Identity::path(&d).ok())
            .is_some_and(|p| vault.store().exists(&p));
        if !taken {
            set_default(vault, Some(slug.clone()))?;
        }
    }

    let text = vault.store().read(&path)?.unwrap_or_default();
    Ok(SaveResult::Saved {
        slug,
        revision: revision(&text),
    })
}

/// Gives new custom fields a placeholder key (from the label) and new bank accounts an id (from
/// the first currency). Existing ones never change: placeholders and pins refer to them.
fn fill_keys(identity: &mut Identity) {
    fill_custom_keys(&mut identity.custom);
    let mut ids: Vec<String> = identity
        .payment_accounts
        .iter()
        .map(|a| a.id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect();
    for account in &mut identity.payment_accounts {
        if account.id.trim().is_empty() {
            let base = account.currencies.first().map(|c| c.to_lowercase());
            let id = unique(
                &word(base.as_deref().unwrap_or(""), '-', "account"),
                &ids,
                '-',
            );
            ids.push(id.clone());
            account.id = id;
        }
    }
}

pub fn make_default(vault: &Vault, slug: &str) -> Result<()> {
    let path = Identity::path(slug)?;
    if !vault.store().exists(&path) {
        return Err(VaultError::NotFound {
            path: path.to_string(),
        });
    }
    set_default(vault, Some(slug.to_owned()))
}

/// Moves the company's folder to the trash, unless a client or an invoice refers to it. The
/// default passes to the next company by name.
pub fn delete(vault: &Vault, slug: &str) -> Result<DeleteResult> {
    let folder = Identity::folder(slug)?;
    if !vault.store().exists(&folder) {
        return Err(VaultError::NotFound {
            path: folder.to_string(),
        });
    }
    // Must be readable: whether this is the default decides which clients use it.
    let default = vault
        .load::<VaultSettings>(&VaultSettings::path())?
        .and_then(|s| s.default_identity);
    let is_default = default.as_deref() == Some(slug);

    let clients = clients_of(vault, slug, is_default)?;
    let invoices = toml_files(vault, &VaultPath::fixed("invoices").join(slug)?)?.len() as u32;
    if !clients.is_empty() || invoices > 0 {
        return Ok(DeleteResult::InUse { clients, invoices });
    }

    vault.store().trash(&folder)?;
    if is_default {
        let next = list(vault)?
            .into_iter()
            .find(|c| c.problem.is_none())
            .map(|c| c.slug);
        set_default(vault, next)?;
    }
    Ok(DeleteResult::Deleted)
}

/// A folder name for a new company: ASCII letters, digits and dashes, unique among `taken`
/// (case ignored, as on most Mac and Windows disks).
pub fn slug_for(name: &str, taken: &[String]) -> String {
    unique(&word(name, '-', "company"), taken, '-')
}

/// An image as a `data:` URL for the form: a file in a company's folder, or one the user just
/// picked and hasn't saved yet.
pub fn image_url(path: &Path) -> Result<String> {
    use base64::Engine;
    let (bytes, kind) = read_image(path)?;
    Ok(format!(
        "data:{};base64,{}",
        kind.mime(),
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ImageKind {
    Png,
    Jpg,
    Svg,
}

impl ImageKind {
    fn of(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Self::Png)
        } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            Some(Self::Jpg)
        } else if std::str::from_utf8(bytes).is_ok_and(svg_root) {
            Some(Self::Svg)
        } else {
            None
        }
    }
    fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpg => "jpg",
            Self::Svg => "svg",
        }
    }
    fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpg => "image/jpeg",
            Self::Svg => "image/svg+xml",
        }
    }
}

/// Whether the document's root element is `<svg`: after a BOM, whitespace, an XML declaration,
/// comments and a doctype. An HTML page with an inline `<svg>` isn't an SVG file.
fn svg_root(text: &str) -> bool {
    /// `r` after a leading `open … close` block, trimmed; `None` if it doesn't start with one.
    fn skip<'a>(r: &'a str, open: &str, close: &str) -> Option<&'a str> {
        let after = r.strip_prefix(open)?;
        let end = after.find(close)?;
        Some(after[end + close.len()..].trim_start())
    }
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    loop {
        if let Some(r) = skip(rest, "<?", "?>").or_else(|| skip(rest, "<!--", "-->")) {
            rest = r;
        } else if rest.starts_with("<!DOCTYPE") || rest.starts_with("<!doctype") {
            match skip(rest, "<!", ">") {
                Some(r) => rest = r,
                None => return false,
            }
        } else {
            return rest.starts_with("<svg");
        }
    }
}

fn read_image(path: &Path) -> Result<(Vec<u8>, ImageKind)> {
    let shown = path.display().to_string();
    // Size first: a huge file picked by mistake is never read into memory.
    let size = std::fs::metadata(path)
        .map_err(|e| VaultError::io(&shown, e))?
        .len();
    if size > MAX_IMAGE_BYTES as u64 {
        return Err(VaultError::Invalid {
            path: shown,
            message: "the image is larger than 5 MB.".into(),
        });
    }
    // A picked file in iCloud Drive that isn't downloaded yet is fetched first.
    let bytes = crate::cloud::read_with(path, crate::cloud::WAIT, || std::fs::read(path))
        .map_err(|e| VaultError::io(&shown, e))?;
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(VaultError::Invalid {
            path: shown,
            message: "the image is larger than 5 MB.".into(),
        });
    }
    let kind = ImageKind::of(&bytes).ok_or_else(|| VaultError::Invalid {
        path: shown,
        message: "this isn't a PNG, JPG or SVG image.".into(),
    })?;
    Ok((bytes, kind))
}

fn prepare(change: &ImageChange) -> Result<Option<(Vec<u8>, ImageKind)>> {
    match change {
        ImageChange::Replace { source } => read_image(Path::new(source)).map(Some),
        ImageChange::Keep | ImageChange::Remove => Ok(None),
    }
}

/// Writes a new image as `<stem>.<ext>` (a file already there goes to the trash first) and sets
/// the field. Returns the old image, to be trashed once the company file is saved.
fn apply(
    vault: &Vault,
    folder: &VaultPath,
    stem: &str,
    change: &ImageChange,
    new: Option<(Vec<u8>, ImageKind)>,
    old: Option<String>,
    field: &mut Option<String>,
) -> Result<Option<VaultPath>> {
    if *change == ImageChange::Keep {
        return Ok(None);
    }
    // A hand-written name that isn't a plain file name in the folder is left alone.
    let mut old = old.and_then(|name| folder.join(&name).ok());
    *field = match new {
        Some((bytes, kind)) => {
            let name = format!("{stem}.{}", kind.extension());
            let target = folder.join(&name)?;
            if vault.store().exists(&target) {
                vault.store().trash(&target)?;
                if old.as_ref() == Some(&target) {
                    old = None; // already in the trash
                }
            }
            vault.store().write_bytes(&target, &bytes)?;
            Some(name)
        }
        None => None,
    };
    Ok(old)
}

/// Folder names under `identities/`.
fn folders(vault: &Vault) -> Result<Vec<String>> {
    Ok(vault
        .store()
        .list(&VaultPath::fixed(Identity::ROOT))?
        .into_iter()
        .filter(|e| e.kind == EntryKind::Folder)
        .filter_map(|e| e.path.file_name().map(str::to_owned))
        .collect())
}

fn default_slug(vault: &Vault) -> Option<String> {
    vault
        .load::<VaultSettings>(&VaultSettings::path())
        .ok()
        .flatten()
        .and_then(|s| s.default_identity)
}

fn set_default(vault: &Vault, slug: Option<String>) -> Result<()> {
    let path = VaultSettings::path();
    let mut settings = vault.load::<VaultSettings>(&path)?.unwrap_or_default();
    settings.default_identity = slug;
    vault.save(&path, &settings)?;
    Ok(())
}

/// Names of the clients billed from this company: those naming it, and, for the default
/// company, those naming none. A client file that can't be read counts when it mentions the
/// company or when it's the default (it may name none): better refuse than orphan a client.
fn clients_of(vault: &Vault, slug: &str, is_default: bool) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in vault.store().list(&VaultPath::fixed("clients"))? {
        let Some(file) = entry.path.file_name().filter(|n| n.ends_with(".toml")) else {
            continue;
        };
        let stem = file.trim_end_matches(".toml");
        let Some(text) = vault.store().read(&entry.path)? else {
            continue;
        };
        let Ok(doc) = text.parse::<toml_edit::DocumentMut>() else {
            if is_default || text.contains(slug) {
                names.push(format!("{stem} (file can't be read)"));
            }
            continue;
        };
        let uses = match doc.get("identity").and_then(|i| i.as_str()) {
            Some(identity) => identity == slug,
            None => is_default,
        };
        if uses {
            let name = doc.get("name").and_then(|n| n.as_str());
            names.push(name.unwrap_or(stem).to_owned());
        }
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
mod tests;
