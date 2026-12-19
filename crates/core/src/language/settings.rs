//! Settings → Languages (#17): the vault's defaults and each language's words, edited in the app
//! (docs/product/behaviour/languages.md, LANG-08 to LANG-10). The words live in
//! `templates/pdf/labels/<language>.toml`; only those typed in are written, and keys or comments
//! Duly doesn't know stay.

use std::collections::BTreeMap;

use serde::Serialize;
use toml_edit::{DocumentMut, Item, Table, value};

use super::{LABELS_DIR, NOT_A_NUMBER_FORMAT, Numbers, code};
use crate::model::VaultSettings;
use crate::pdf::labels;
use crate::records::{revision, revision_of};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// `vault.toml`'s language, date format and number format; empty for one it doesn't set.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Defaults {
    pub language: String,
    pub date_format: String,
    pub number_format: String,
    /// Revision of `vault.toml` when read.
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Change {
    Done {
        revision: String,
    },
    /// The file changed since it was read; nothing was written.
    ChangedOnDisk,
}

/// One word a PDF prints.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Word {
    /// As the labels file names it: `to`, or `statement.title` for one under `[statement]`.
    pub key: String,
    /// What it is on the page, for the form: `To (the client)`.
    pub label: String,
    /// Which document: `invoice` (with quotes and credit notes) or `statement`.
    pub group: String,
    /// What prints when the file doesn't give it: the built-in language's word, else English.
    pub standard: String,
    /// What the file gives.
    pub value: Option<String>,
    /// The built-in templates print it in capitals, as a heading: `Bill to` prints `BILL TO`.
    pub capitals: bool,
}

/// A language's words, opened for editing.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct WordsState {
    pub code: String,
    pub built_in: bool,
    /// The vault has its labels file.
    pub file: bool,
    pub words: Vec<Word>,
    /// Revision of the labels file when read; `none` when there is none.
    pub revision: String,
}

/// Every word, in the order the form shows them: (key, what it is).
const WORDS: [(&str, &str); 45] = [
    ("invoice", "Invoice title"),
    ("number", "Invoice number"),
    ("draft", "Draft mark"),
    ("issue_date", "Date of issue"),
    ("supply_date", "Date of supply"),
    ("period", "Service period"),
    ("due_date", "Due date"),
    ("from", "From (you)"),
    ("to", "To (the client)"),
    ("description", "Description column"),
    ("quantity", "Quantity column"),
    ("unit", "Unit column"),
    ("rate", "Rate column"),
    ("tax", "Tax column"),
    ("amount", "Amount column"),
    ("subtotal", "Subtotal"),
    ("tax_summary", "Tax summary"),
    ("vat", "VAT, before a rate"),
    ("no_vat", "No VAT"),
    ("on", "Between a tax and the amount it's on"),
    ("total", "Total"),
    ("payment", "Payment details"),
    ("reference", "Payment reference"),
    ("quote", "Quote title"),
    ("quote_number", "Quote number"),
    ("valid_until", "Valid until"),
    ("credit_note", "Credit note title"),
    ("credit_note_number", "Credit note number"),
    ("corrects", "Corrects invoice"),
    ("statement.title", "Statement title"),
    ("statement.open_on", "Open invoices on"),
    ("statement.from", "From (you)"),
    ("statement.to", "To (the client)"),
    ("statement.invoice", "Invoice column"),
    ("statement.issued", "Issued column"),
    ("statement.due", "Due column"),
    ("statement.total", "Total column"),
    ("statement.owed", "Still owed column"),
    ("statement.late", "Late column"),
    ("statement.owed_in_all", "Owed in all"),
    ("statement.of_that_late", "Of that, late"),
    ("statement.how_to_pay", "How to pay"),
    ("statement.day", "One day late; {n} is the number"),
    ("statement.days", "Days late; {n} is the number"),
    (
        "statement.days_few",
        "2 to 4 days late, where the language says it differently",
    ),
];

/// The words the built-in templates print in capitals (`caption` in default.typ, statement.typ).
const CAPITALS: [&str; 19] = [
    "from",
    "to",
    "payment",
    "description",
    "quantity",
    "unit",
    "rate",
    "tax",
    "amount",
    "statement.from",
    "statement.to",
    "statement.invoice",
    "statement.issued",
    "statement.due",
    "statement.total",
    "statement.owed",
    "statement.late",
    "statement.owed_in_all",
    "statement.how_to_pay",
];

fn invalid(path: &str, message: String) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message,
    }
}

/// `code` as a labels file is named, or why it isn't a language code.
fn checked(language: &str) -> Result<String> {
    let c = code(language);
    let mut parts = c.split('-');
    let first = parts.next().unwrap_or_default();
    let ok = (2..=3).contains(&first.len())
        && first.chars().all(|x| x.is_ascii_lowercase())
        && parts
            .all(|p| (1..=8).contains(&p.len()) && p.chars().all(|x| x.is_ascii_alphanumeric()));
    if ok {
        Ok(c)
    } else {
        Err(invalid(
            LABELS_DIR,
            format!(
                "\"{}\" isn't a language code: use two or three letters, like de or fr, or a region after a dash, like fr-ch.",
                language.trim()
            ),
        ))
    }
}

fn labels_path(c: &str) -> Result<VaultPath> {
    VaultPath::new(&format!("{LABELS_DIR}/{c}.toml"))
}

pub fn load_defaults(vault: &Vault) -> Result<Defaults> {
    let path = VaultSettings::path();
    let (settings, text) = vault
        .load_with_text::<VaultSettings>(&path)?
        .unwrap_or_default();
    Ok(Defaults {
        language: settings.language.unwrap_or_default(),
        date_format: settings.date_format.unwrap_or_default(),
        number_format: settings.number_format.unwrap_or_default(),
        revision: revision(&text),
    })
}

/// Writes the three into `vault.toml`; a blank one is taken out. `base`: the revision read.
pub fn save_defaults(
    vault: &Vault,
    language: &str,
    date_format: &str,
    number_format: &str,
    base: &str,
) -> Result<Change> {
    let path = VaultSettings::path();
    let language = language.trim();
    if !language.is_empty() {
        checked(language)?;
    }
    let number_format = number_format.trim();
    if !number_format.is_empty() && Numbers::parse(number_format).is_none() {
        return Err(invalid(path.as_str(), NOT_A_NUMBER_FORMAT.to_owned()));
    }
    let Some((mut settings, text)) = vault.load_with_text::<VaultSettings>(&path)? else {
        return Ok(Change::ChangedOnDisk);
    };
    if revision(&text) != base {
        return Ok(Change::ChangedOnDisk);
    }
    let some = |s: &str| (!s.trim().is_empty()).then(|| s.trim().to_owned());
    settings.language = some(language);
    settings.date_format = some(date_format);
    settings.number_format = some(number_format);
    vault.save(&path, &settings)?;
    Ok(Change::Done {
        revision: revision(&vault.store().read(&path)?.unwrap_or_default()),
    })
}

/// How a date and an amount print with these defaults, for a client that sets none of its own.
pub fn defaults_example(
    language: &str,
    date_format: &str,
    number_format: &str,
    day: chrono::NaiveDate,
) -> super::Example {
    let some = |s: &str| (!s.trim().is_empty()).then(|| s.trim().to_owned());
    let settings = VaultSettings {
        language: some(language),
        date_format: some(date_format),
        number_format: some(number_format),
        ..Default::default()
    };
    let mut example = super::example(&settings, "", "", "", day);
    if some(number_format).is_some_and(|n| Numbers::parse(&n).is_none()) {
        example.problem = Some(NOT_A_NUMBER_FORMAT.to_owned());
    }
    example
}

/// `language`'s words: what the labels file gives, and what prints without it.
pub fn load_words(vault: &Vault, language: &str) -> Result<WordsState> {
    let c = checked(language)?;
    let path = labels_path(&c)?;
    let text = vault.store().read(&path)?;
    let file: toml::Table = match &text {
        Some(t) => t.parse().map_err(|e: toml::de::Error| {
            invalid(
                path.as_str(),
                format!("This labels file can't be read: {}", e.message()),
            )
        })?,
        None => toml::Table::new(),
    };
    let standard = serde_json::to_value(labels::built_in(&c))
        .map_err(|e| invalid(path.as_str(), e.to_string()))?;
    let words = WORDS
        .iter()
        .map(|(key, label)| {
            let (group, given, built) = match key.split_once('.') {
                Some((table, name)) => (
                    table,
                    file.get(table).and_then(|s| s.get(name)),
                    &standard[table][name],
                ),
                None => ("invoice", file.get(*key), &standard[*key]),
            };
            Word {
                key: (*key).to_owned(),
                label: (*label).to_owned(),
                group: group.to_owned(),
                standard: built.as_str().unwrap_or_default().to_owned(),
                value: given.and_then(|v| v.as_str()).map(str::to_owned),
                capitals: CAPITALS.contains(key),
            }
        })
        .collect();
    Ok(WordsState {
        built_in: super::BUILT_IN.contains(&c.as_str()),
        file: text.is_some(),
        revision: revision_of(text.as_deref()),
        code: c,
        words,
    })
}

/// Writes `words` (key to word, as [`Word::key`]) into the language's labels file: a blank word
/// is taken out, so the built-in one prints. `base`: the revision read, `none` for a new file.
pub fn save_words(
    vault: &Vault,
    language: &str,
    words: &BTreeMap<String, String>,
    base: &str,
) -> Result<Change> {
    let c = checked(language)?;
    let path = labels_path(&c)?;
    let current = vault.store().read(&path)?;
    if revision_of(current.as_deref()) != base {
        return Ok(Change::ChangedOnDisk);
    }
    let mut doc = match &current {
        Some(t) => crate::vault::parse(&path, t)?,
        None => DocumentMut::new(),
    };
    for (key, _) in WORDS {
        let word = words.get(key).map(|w| w.trim()).filter(|w| !w.is_empty());
        match key.split_once('.') {
            None => match word {
                Some(w) => doc[key] = value(w),
                None => {
                    doc.remove(key);
                }
            },
            Some((table, name)) => {
                let has = doc.get(table).is_some_and(Item::is_table);
                match word {
                    Some(w) => {
                        if !has {
                            doc.insert(table, Item::Table(Table::new()));
                        }
                        doc[table][name] = value(w);
                    }
                    None if has => {
                        if let Some(t) = doc[table].as_table_mut() {
                            t.remove(name);
                        }
                    }
                    None => {}
                }
            }
        }
    }
    if doc
        .get("statement")
        .and_then(Item::as_table)
        .is_some_and(|t| t.is_empty())
        && current
            .as_deref()
            .is_none_or(|t| !t.contains("[statement]"))
    {
        doc.remove("statement");
    }
    let text = doc.to_string();
    vault.store().write(&path, &text)?;
    Ok(Change::Done {
        revision: revision(&text),
    })
}

/// Moves the language's labels file to the vault's trash: a built-in language prints its own
/// words again, another one is gone. `base`: the revision read.
pub fn delete_words(vault: &Vault, language: &str, base: &str) -> Result<Change> {
    let c = checked(language)?;
    let path = labels_path(&c)?;
    let current = vault.store().read(&path)?;
    if revision_of(current.as_deref()) != base {
        return Ok(Change::ChangedOnDisk);
    }
    if current.is_some() {
        vault.delete(&path)?;
    }
    Ok(Change::Done {
        revision: revision_of(None),
    })
}

#[cfg(test)]
mod tests;
