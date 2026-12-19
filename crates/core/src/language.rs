//! What a client receives, in their language (#10): the language, date format and number format a
//! PDF or email uses, and the languages the vault has words for (docs/product/behaviour/languages.md).

use chrono::NaiveDate;
use serde::Serialize;

use crate::model::{Client, Snapshot, VaultSettings};
use crate::vault::{Result, Vault, VaultPath};

/// The languages with words built in: English and Serbian (Latin).
pub const BUILT_IN: [&str; 2] = ["en", "sr"];

/// Where a vault gives a language its words: `templates/pdf/labels/<language>.toml`.
pub const LABELS_DIR: &str = "templates/pdf/labels";

/// Serbian in Latin script: `sr`, `sr-Latn`, `sr-Latn-RS`, `sr-RS` (not `sr-Cyrl`).
pub fn is_serbian(language: &str) -> bool {
    let l = language.trim().to_ascii_lowercase();
    l == "sr" || (l.starts_with("sr-") && !l.contains("cyrl"))
}

/// `language` as files are named: trimmed and lower case; `sr-Latn-RS` stays whole.
pub fn code(language: &str) -> String {
    language.trim().to_ascii_lowercase()
}

/// The names a language's files may have, most exact first: `sr-latn-rs`, then `sr`.
pub fn file_codes(language: &str) -> Vec<String> {
    let full = code(language);
    let mut out = vec![full.clone()];
    if let Some((base, _)) = full.split_once('-')
        && !base.is_empty()
    {
        out.push(base.to_owned());
    }
    out.retain(|c| !c.is_empty());
    out
}

/// How numbers print: what groups thousands (may be none) and what comes before the decimals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numbers {
    group: String,
    decimal: String,
}

impl Numbers {
    /// From an example of `1234.56` written out: `1,234.56`, `1.234,56`, `1 234,56`, `1'234.56`,
    /// `1234,56`. None when it isn't one.
    pub fn parse(example: &str) -> Option<Self> {
        let e = example.trim();
        let rest = e.strip_prefix('1')?;
        let at = rest.find("234")?;
        let group = &rest[..at];
        let decimal = rest[at + 3..].strip_suffix("56")?;
        let digit = |s: &str| s.chars().any(|c| c.is_ascii_digit());
        if decimal.is_empty() || digit(group) || digit(decimal) || group == decimal {
            return None;
        }
        Some(Self {
            group: group.to_owned(),
            decimal: decimal.to_owned(),
        })
    }

    /// The language's own: Serbian `1.234,56`, any other `1,234.56`.
    pub fn of_language(language: &str) -> Self {
        let (group, decimal) = if is_serbian(language) {
            (".", ",")
        } else {
            (",", ".")
        };
        Self {
            group: group.into(),
            decimal: decimal.into(),
        }
    }

    /// `minor` in the currency's minor units (ISO 4217), without the currency: `1.450,00`.
    pub fn amount(&self, minor: i64, currency: &str) -> String {
        let digits = crate::money::minor_digits(currency) as usize;
        let sign = if minor < 0 { "-" } else { "" };
        let abs = minor.unsigned_abs().to_string();
        let abs = format!("{abs:0>width$}", width = digits + 1);
        let (whole, fraction) = abs.split_at(abs.len() - digits);
        let mut grouped = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i).is_multiple_of(3) {
                grouped.push_str(&self.group);
            }
            grouped.push(c);
        }
        if digits == 0 {
            format!("{sign}{grouped}")
        } else {
            format!("{sign}{grouped}{}{fraction}", self.decimal)
        }
    }

    /// A plain number written with a point (`2.5`, `5.5%`) with this format's decimal sign.
    pub fn decimal(&self, text: &str) -> String {
        text.replace('.', &self.decimal)
    }
}

/// The language and formats one PDF or email uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Style {
    pub language: String,
    pub date_format: String,
    pub numbers: Numbers,
}

/// The first of these that says something.
fn first<'a>(values: impl IntoIterator<Item = Option<&'a str>>) -> Option<&'a str> {
    values
        .into_iter()
        .flatten()
        .map(str::trim)
        .find(|v| !v.is_empty())
}

impl Style {
    /// A sent invoice's own (`snapshot`), else the client's, else the vault's. `date_fallback` is
    /// the format when none is set.
    pub fn of(
        settings: &VaultSettings,
        client: Option<&Client>,
        snapshot: Option<&Snapshot>,
        date_fallback: &str,
    ) -> Self {
        let language = first([
            snapshot.and_then(|s| s.language.as_deref()),
            client.and_then(|c| c.language.as_deref()),
            settings.language.as_deref(),
        ])
        .unwrap_or("en")
        .to_owned();
        let date_format = first([
            snapshot.and_then(|s| s.date_format.as_deref()),
            client.and_then(|c| c.date_format.as_deref()),
            settings.date_format.as_deref(),
        ])
        .unwrap_or(date_fallback)
        .to_owned();
        // A format that isn't one is passed over, as if not set. A client's own language brings
        // its numbers with it, before the vault's format: a Serbian client gets 1.234,56.
        let parsed = |v: Option<&str>| v.and_then(Numbers::parse);
        let client_language = client.and_then(|c| first([c.language.as_deref()]));
        let numbers = parsed(snapshot.and_then(|s| s.number_format.as_deref()))
            .or_else(|| parsed(client.and_then(|c| c.number_format.as_deref())))
            .or_else(|| client_language.map(Numbers::of_language))
            .or_else(|| parsed(settings.number_format.as_deref()))
            .unwrap_or_else(|| Numbers::of_language(&language));
        Self {
            language,
            date_format,
            numbers,
        }
    }

    pub fn date(&self, day: NaiveDate) -> String {
        crate::placeholders::format_date(day, &self.date_format, &self.language)
    }

    /// An ISO date (`2026-12-10`) in this style; text that isn't one stays as it is.
    pub fn iso(&self, iso: &str) -> String {
        crate::invoices::compute::date(iso).map_or_else(|| iso.to_owned(), |d| self.date(d))
    }

    /// The number format as an example, as `number_format` is written: `1.234,56`.
    pub fn number_example(&self) -> String {
        self.numbers.amount(123456, "EUR")
    }
}

/// A language the PDF has words for.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Language {
    /// `en`, `sr`, `de`: as `language` is written.
    pub code: String,
    /// Built into the app; else only from the vault's labels file.
    pub built_in: bool,
    /// The vault has `templates/pdf/labels/<code>.toml`, changing or giving its words.
    pub file: bool,
}

/// The built-in languages, then those the vault has a labels file for.
pub fn languages(vault: &Vault) -> Result<Vec<Language>> {
    let mut files: Vec<String> = Vec::new();
    for entry in vault.store().list(&VaultPath::fixed(LABELS_DIR))? {
        if let Some(name) = entry.path.file_name()
            && let Some(stem) = name.strip_suffix(".toml")
            && !stem.trim().is_empty()
        {
            files.push(code(stem));
        }
    }
    let mut out: Vec<Language> = BUILT_IN
        .iter()
        .map(|c| Language {
            code: (*c).to_owned(),
            built_in: true,
            file: files.iter().any(|f| f == c),
        })
        .collect();
    files.sort();
    for f in files {
        if !out.iter().any(|l| l.code == f) {
            out.push(Language {
                code: f,
                built_in: false,
                file: true,
            });
        }
    }
    Ok(out)
}

/// Said of a number format [`Numbers::parse`] can't read.
pub const NOT_A_NUMBER_FORMAT: &str =
    "Not a number format Duly can read: write 1234.56 as you want it, like 1.234,56 or 1 234,56.";

/// How a date and an amount print with these settings: the client form's example.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Example {
    pub date: String,
    pub amount: String,
    /// What is wrong with the number format; none when it is one, or empty.
    pub problem: Option<String>,
}

/// `language`, `date_format` and `number_format` as the client form has them; empty ones fall
/// back to the vault's, as a PDF's would.
pub fn example(
    settings: &VaultSettings,
    language: &str,
    date_format: &str,
    number_format: &str,
    day: NaiveDate,
) -> Example {
    let client = Client {
        language: Some(language.to_owned()),
        date_format: Some(date_format.to_owned()),
        number_format: Some(number_format.to_owned()),
        ..Default::default()
    };
    let style = Style::of(settings, Some(&client), None, "YYYY-MM-DD");
    let problem = (!number_format.trim().is_empty() && Numbers::parse(number_format).is_none())
        .then(|| NOT_A_NUMBER_FORMAT.to_owned());
    Example {
        date: style.date(day),
        amount: format!("{} EUR", style.numbers.amount(145000, "EUR")),
        problem,
    }
}

/// `example` with the vault's settings.
pub fn example_in(
    vault: &Vault,
    language: &str,
    date_format: &str,
    number_format: &str,
    day: NaiveDate,
) -> Result<Example> {
    let settings = vault
        .load::<VaultSettings>(&VaultSettings::path())?
        .unwrap_or_default();
    Ok(example(
        &settings,
        language,
        date_format,
        number_format,
        day,
    ))
}

pub mod settings;

#[cfg(test)]
mod tests;
