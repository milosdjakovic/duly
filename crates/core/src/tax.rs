//! Tax codes: load and save `tax.toml`, presets by country, warnings, where a code is used, and
//! which code a line gets. Format and the chain: docs/vault-format/tax.md, decisions 0017, 0020.
//! Behaviour: docs/product/behaviour/tax.md.
//!
//! Country specifics live only in [`presets`]; everything else works the same for any country.

use serde::Serialize;

use crate::model::{TaxCode, TaxFile, TaxThreshold, TaxWhen};
pub use crate::records::SaveResult;
use crate::records::{revision_of, toml_files, unique, word};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// `source` of a code copied from a preset, until the user names who confirmed the wording.
pub const PRESET_SOURCE: &str = "preset; confirm with accountant";

/// The categories of EN 16931 (UNCL 5305) the app knows.
pub const CATEGORIES: [&str; 9] = ["S", "Z", "E", "AE", "K", "G", "O", "L", "M"];

/// `tax.toml` opened for editing. A missing file is an empty one.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct TaxState {
    pub file: TaxFile,
    /// Identifies the file's content when it was read ("none" when there is no file).
    pub revision: String,
}

/// What the editor shows next to a code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct TaxCheck {
    /// What doesn't fit, in plain words. Saving still works.
    pub warnings: Vec<String>,
    /// The wording still comes from a preset: "confirm it with your accountant".
    pub unconfirmed: bool,
}

/// A starting point the user can copy into `tax.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct TaxPreset {
    /// ISO 3166 alpha-2 of the country it's for; none = any country.
    pub country: Option<String>,
    pub code: TaxCode,
}

/// Presets for the company's country, plus ones for any country. Copies, never links.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct TaxPresets {
    pub codes: Vec<TaxPreset>,
    /// The country's VAT registration limits, if the app knows them: starting points to check.
    pub thresholds: Vec<TaxThreshold>,
    /// The codes behind the company form's "In the VAT system" switch, where the country has them.
    pub vat_switch: Option<VatSwitch>,
}

/// "In the VAT system" on a company (decision 2026-12-17-1249): ids of presets in the same
/// [`TaxPresets`]. Off: `off` for every client. On: `home` for clients in the company's country,
/// `abroad` for the rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct VatSwitch {
    pub off: String,
    pub home: String,
    pub abroad: String,
}

/// What deleting a code did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum TaxDeleteResult {
    Deleted,
    /// Nothing changed: these files name the code (see [`uses`]).
    InUse {
        paths: Vec<String>,
    },
    /// The file changed since it was opened; nothing changed.
    ChangedOnDisk,
}

pub fn load(vault: &Vault) -> Result<TaxState> {
    match vault.load_with_text::<TaxFile>(&TaxFile::path())? {
        Some((file, text)) => Ok(TaxState {
            file,
            revision: revision_of(Some(&text)),
        }),
        None => Ok(TaxState {
            file: TaxFile::default(),
            revision: revision_of(None),
        }),
    }
}

/// Saves the whole file if it is still the one at `base`. New codes get an id from their label;
/// ids never change otherwise. The first code becomes the default when none is set.
pub fn save(vault: &Vault, mut file: TaxFile, base: &str) -> Result<SaveResult> {
    let path = TaxFile::path();
    if revision_of(vault.store().read(&path)?.as_deref()) != base {
        return Ok(SaveResult::ChangedOnDisk);
    }
    tidy(&mut file);
    vault.save(&path, &file)?;
    Ok(SaveResult::Saved {
        slug: "tax".into(),
        revision: revision_of(vault.store().read(&path)?.as_deref()),
    })
}

fn tidy(file: &mut TaxFile) {
    let mut ids: Vec<String> = Vec::new();
    for code in &mut file.codes {
        code.label = code.label.trim().to_owned();
        code.category = code.category.trim().to_uppercase();
        let base = match code.id.trim() {
            "" => word(&code.label, '-', "code"),
            id => id.to_owned(),
        };
        // A copy of a code already in the file (a preset added twice) gets its own id.
        code.id = unique(&base, &ids, '-');
        ids.push(code.id.clone());
        for text in [&mut code.note, &mut code.exemption_code, &mut code.source] {
            if text.as_deref().is_some_and(|t| t.trim().is_empty()) {
                *text = None;
            }
        }
        if let Some(when) = &mut code.when {
            for list in [&mut when.countries, &mut when.not_countries] {
                for c in list.iter_mut() {
                    *c = c.trim().to_uppercase();
                }
                list.retain(|c| !c.is_empty());
            }
            when.identities.retain(|c| !c.trim().is_empty());
            if *when == TaxWhen::default() {
                code.when = None;
            }
        }
    }
    if file.default.as_deref().is_none_or(str::is_empty) {
        file.default = file.codes.first().map(|c| c.id.clone());
    }
}

/// Warnings for a code: the category, the rate and the note must tell the same story.
pub fn check(code: &TaxCode) -> TaxCheck {
    let mut warnings = Vec::new();
    let category = code.category.trim().to_uppercase();
    let rate = code.rate();
    let said = |t: &Option<String>| t.as_deref().is_some_and(|t| !t.trim().is_empty());
    if code.label.trim().is_empty() {
        warnings.push("Give the code a name, so you can pick it.".to_owned());
    }
    if !CATEGORIES.contains(&category.as_str()) {
        warnings.push(format!(
            "“{}” isn't a standard category. Use one of {}.",
            code.category.trim(),
            CATEGORIES.join(", ")
        ));
    } else if category == "S" && rate == 0 {
        warnings.push("Standard rate (S) needs a rate above 0 %.".to_owned());
    } else if !matches!(category.as_str(), "S" | "L" | "M") && rate > 0 {
        warnings.push(format!(
            "Category {category} charges no VAT, so the rate should be 0 %."
        ));
    }
    // Outside the scope of VAT (O) needs no stated reason: whether to print one is the company's call.
    if rate == 0
        && !matches!(category.as_str(), "S" | "O")
        && !said(&code.note)
        && !said(&code.exemption_code)
    {
        warnings.push(
            "Add the note printed on the invoice, or a reason code, so the invoice says why no VAT is charged."
                .to_owned(),
        );
    }
    TaxCheck {
        warnings,
        unconfirmed: code
            .source
            .as_deref()
            .is_none_or(|s| s.trim().is_empty() || s.trim() == PRESET_SOURCE),
    }
}

/// The code a line gets: the first named code that exists (`named`, most specific first: line,
/// service, schedule, client, company), else the first code whose `when` matches, else the
/// default. Decision 0020.
pub fn resolve<'a>(
    file: &'a TaxFile,
    named: &[Option<&str>],
    client_country: Option<&str>,
    company: Option<&str>,
) -> Option<&'a TaxCode> {
    named
        .iter()
        .flatten()
        .find_map(|id| file.code(id))
        .or_else(|| {
            file.codes.iter().find(|c| {
                c.when
                    .as_ref()
                    .is_some_and(|w| w.matches(client_country, company))
            })
        })
        .or_else(|| file.default.as_deref().and_then(|id| file.code(id)))
}

/// Which code a company's clients get, by where they are: one row per country.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct CompanyTaxRow {
    /// ISO 3166 alpha-2; none = every other country (or every client, when the company names
    /// its code).
    pub country: Option<String>,
    /// The code's id; none when nothing applies.
    pub code: Option<String>,
}

/// The rows a company's Tax section shows: its own country, each other country a rule names,
/// then everyone else. A company that names its code gets one row. Empty without codes.
pub fn for_company(
    file: &TaxFile,
    tax: Option<&str>,
    tax_abroad: Option<&str>,
    country: Option<&str>,
    company: Option<&str>,
) -> Vec<CompanyTaxRow> {
    if file.codes.is_empty() {
        return Vec::new();
    }
    let named =
        |client: Option<&str>| crate::model::abroad_or_home(tax, tax_abroad, country, client);
    let id = |client: Option<&str>| {
        resolve(file, &[named(client)], client, company).map(|c| c.id.clone())
    };
    let one = tax_abroad.is_none_or(|a| Some(a) == tax);
    if let Some(named) = tax.filter(|_| one).and_then(|t| file.code(t)) {
        return vec![CompanyTaxRow {
            country: None,
            code: Some(named.id.clone()),
        }];
    }
    let mut countries: Vec<String> = country.map(str::to_uppercase).into_iter().collect();
    for w in file.codes.iter().filter_map(|c| c.when.as_ref()) {
        for c in w.countries.iter().chain(&w.not_countries) {
            let c = c.to_uppercase();
            if !countries.contains(&c) {
                countries.push(c);
            }
        }
    }
    // "Everyone else": a code no rule names (user-assigned in ISO 3166, never a real country).
    let elsewhere = ["ZZ", "XZ", "QZ"]
        .into_iter()
        .find(|c| !countries.iter().any(|n| n == c))
        .unwrap_or("ZZ");
    let mut rows: Vec<CompanyTaxRow> = countries
        .iter()
        .map(|c| CompanyTaxRow {
            country: Some(c.clone()),
            code: id(Some(c)),
        })
        .collect();
    let rest = id(Some(elsewhere));
    // A country that gets what everyone else gets needs no row of its own, except the company's.
    let home = country.map(str::to_uppercase);
    rows.retain(|r| r.country == home || r.code != rest);
    rows.push(CompanyTaxRow {
        country: None,
        code: rest,
    });
    rows
}

/// Removes a code, unless something names it (the default included) or the file moved on since
/// `base`. Checked and written in one step, so nothing is left pointing at a missing code.
pub fn delete(vault: &Vault, id: &str, base: &str) -> Result<TaxDeleteResult> {
    let path = TaxFile::path();
    let text = vault.store().read(&path)?;
    if revision_of(text.as_deref()) != base {
        return Ok(TaxDeleteResult::ChangedOnDisk);
    }
    let mut file = load(vault)?.file;
    if file.code(id).is_none() {
        return Err(VaultError::NotFound {
            path: format!("{} ({id})", TaxFile::FILE),
        });
    }
    let paths = uses(vault, id)?;
    if !paths.is_empty() {
        return Ok(TaxDeleteResult::InUse { paths });
    }
    file.codes.retain(|c| c.id != id);
    vault.save(&path, &file)?;
    Ok(TaxDeleteResult::Deleted)
}

/// Where a code is used: the default, services, clients, companies and schedules naming it
/// (`tax = "<id>"`), as paths in the vault. A file that can't be read counts if it mentions the
/// id: better refuse a delete than leave something pointing at nothing.
pub fn uses(vault: &Vault, id: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    if let Some(text) = vault.store().read(&TaxFile::path())?
        && let Ok(file) = toml::from_str::<TaxFile>(&text)
        && file.default.as_deref() == Some(id)
    {
        out.push(format!("{} (the default code)", TaxFile::FILE));
    }
    let mut files = vec![VaultPath::fixed(crate::model::ServiceList::FILE)];
    for dir in ["clients", "identities", "schedules"] {
        files.extend(toml_files(vault, &VaultPath::fixed(dir))?);
    }
    for path in files {
        let Some(text) = vault.store().read(&path)? else {
            continue;
        };
        let hit = match text.parse::<toml_edit::DocumentMut>() {
            Ok(doc) => names_tax(doc.as_item(), id),
            Err(_) => text.contains(id),
        };
        if hit {
            out.push(path.to_string());
        }
    }
    Ok(out)
}

/// A `tax = "<id>"` or `tax_abroad = "<id>"` key anywhere in the document.
fn names_tax(item: &toml_edit::Item, id: &str) -> bool {
    let table = |t: &dyn toml_edit::TableLike| {
        t.iter().any(|(k, v)| {
            (matches!(k, "tax" | "tax_abroad") && v.as_str() == Some(id)) || names_tax(v, id)
        })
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

/// Presets for `country` (the company's), then the ones for any country.
pub fn presets(country: Option<&str>) -> TaxPresets {
    let country = country.map(str::to_uppercase);
    let codes = all_presets()
        .into_iter()
        .filter(|p| p.country.is_none() || p.country == country)
        .collect();
    let limit = |amount: i64, currency: &str, window: &str, basis: &str, label: Option<&str>| {
        TaxThreshold {
            amount: Some(amount),
            currency: Some(currency.into()),
            window: Some(window.into()),
            months: (window == "rolling").then_some(12),
            basis: Some(basis.into()),
            label: label.map(Into::into),
            ..Default::default()
        }
    };
    // Starting points (F043, decision 0029): amounts and rules as published, to check with an
    // accountant.
    let thresholds = match country.as_deref() {
        Some("RS") => vec![limit(800_000_000, "RSD", "rolling", "paid", None)],
        Some("GB") => vec![limit(9_000_000, "GBP", "rolling", "supplied", None)],
        Some("DE") => vec![
            limit(
                2_500_000,
                "EUR",
                "previous-year",
                "supplied",
                Some("Last year"),
            ),
            limit(
                10_000_000,
                "EUR",
                "calendar-year",
                "supplied",
                Some("This year"),
            ),
        ],
        Some("HR") => vec![
            limit(
                6_000_000,
                "EUR",
                "previous-year",
                "supplied",
                Some("Last year"),
            ),
            limit(
                6_000_000,
                "EUR",
                "calendar-year",
                "supplied",
                Some("This year"),
            ),
        ],
        _ => Vec::new(),
    };
    let vat_switch = match country.as_deref() {
        Some("RS") => Some(VatSwitch {
            off: "rs-not-vat-registered".into(),
            home: "rs-standard".into(),
            abroad: "rs-services-abroad".into(),
        }),
        _ => None,
    };
    TaxPresets {
        codes,
        thresholds,
        vat_switch,
    }
}

fn all_presets() -> Vec<TaxPreset> {
    fn code(id: &str, label: &str, category: &str, rate_bp: u32, note: &str) -> TaxCode {
        TaxCode {
            id: id.into(),
            label: label.into(),
            category: category.into(),
            rate_bp: Some(rate_bp),
            note: (!note.is_empty()).then(|| note.into()),
            source: Some(PRESET_SOURCE.into()),
            ..Default::default()
        }
    }
    let rs = Some("RS".to_owned());
    vec![
        TaxPreset {
            country: rs.clone(),
            code: code(
                "rs-not-vat-registered",
                "Not in the VAT system",
                "O",
                0,
                "Not registered for VAT.",
            ),
        },
        TaxPreset {
            country: rs.clone(),
            code: TaxCode {
                counts_toward_threshold: Some(false),
                when: Some(TaxWhen {
                    not_countries: vec!["RS".into()],
                    ..Default::default()
                }),
                ..code(
                    "rs-services-abroad",
                    "No Serbian VAT: services to a foreign client",
                    "O",
                    0,
                    "",
                )
            },
        },
        TaxPreset {
            country: rs.clone(),
            code: TaxCode {
                when: Some(TaxWhen {
                    countries: vec!["RS".into()],
                    ..Default::default()
                }),
                ..code("rs-standard", "Serbian VAT 20 %", "S", 2000, "")
            },
        },
        TaxPreset {
            country: rs,
            code: code("rs-reduced", "Serbian VAT 10 %", "S", 1000, ""),
        },
        // United States: no VAT; sales tax is per state and rarely on services. Picked on the
        // company ("Clients in the United States", "Clients abroad"), not by a rule.
        TaxPreset {
            country: Some("US".to_owned()),
            code: code(
                "us-no-sales-tax",
                "No sales tax",
                "O",
                0,
                "No sales tax charged.",
            ),
        },
        TaxPreset {
            country: Some("US".to_owned()),
            code: TaxCode {
                counts_toward_threshold: Some(false),
                ..code(
                    "us-outside-us-tax",
                    "Outside US tax: client abroad",
                    "O",
                    0,
                    "No US sales tax: services to a customer outside the United States. Any VAT or GST due in the customer's country is accounted for by the customer.",
                )
            },
        },
        TaxPreset {
            country: None,
            code: code(
                "not-vat-registered",
                "Not registered for VAT",
                "O",
                0,
                "The supplier is not registered for VAT.",
            ),
        },
        TaxPreset {
            country: None,
            code: TaxCode {
                exemption_code: Some("VATEX-EU-AE".into()),
                ..code(
                    "eu-reverse-charge",
                    "EU reverse charge",
                    "AE",
                    0,
                    "Reverse charge: VAT to be accounted for by the recipient, Article 196, Council Directive 2006/112/EC.",
                )
            },
        },
        TaxPreset {
            country: None,
            code: code(
                "uk-reverse-charge",
                "UK reverse charge",
                "AE",
                0,
                "Reverse charge: the customer accounts for the VAT to HMRC.",
            ),
        },
        TaxPreset {
            country: None,
            code: TaxCode {
                exemption_code: Some("VATEX-EU-G".into()),
                ..code(
                    "export",
                    "Export outside the EU",
                    "G",
                    0,
                    "Export: VAT not charged, the supply is outside the territory.",
                )
            },
        },
    ]
}

#[cfg(test)]
mod tests;
