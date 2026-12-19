//! The words a PDF prints, in the client's language (#10): English and Serbian (Latin) built in,
//! and `templates/pdf/labels/<language>.toml` in the vault for any other language, or to change a
//! built-in one's words. A word the file leaves out is the built-in language's, else English.

use serde::{Deserialize, Serialize};

use crate::language::{self, LABELS_DIR};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// An invoice's words, `labels` in its data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Labels {
    /// The title: INVOICE, or the quote's or credit note's as the document is one.
    pub invoice: String,
    pub draft: String,
    /// "Invoice no.", or the quote's or credit note's.
    pub number: String,
    pub issue_date: String,
    pub supply_date: String,
    pub period: String,
    /// "Due date", or `valid_until` on a quote.
    pub due_date: String,
    pub from: String,
    pub to: String,
    pub description: String,
    pub quantity: String,
    pub unit: String,
    pub rate: String,
    pub tax: String,
    pub amount: String,
    pub subtotal: String,
    pub total: String,
    pub payment: String,
    /// "Reference", before what the payer quotes with the payment (the invoice number).
    pub reference: String,
    pub tax_summary: String,
    /// "VAT", before a rate in the tax summary.
    pub vat: String,
    /// "No VAT", for a category that charges none.
    pub no_vat: String,
    /// "on", between a tax and the amount it's on.
    pub on: String,
    /// "Corrects invoice", before the number a credit note corrects.
    pub corrects: String,
    pub quote: String,
    pub quote_number: String,
    pub valid_until: String,
    pub credit_note: String,
    pub credit_note_number: String,
}

/// A statement's words, `labels` in its data and `[statement]` in a labels file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatementLabels {
    pub title: String,
    /// "Open invoices on", before the day.
    pub open_on: String,
    pub from: String,
    pub to: String,
    pub invoice: String,
    pub issued: String,
    pub due: String,
    pub total: String,
    pub owed: String,
    pub late: String,
    pub owed_in_all: String,
    pub of_that_late: String,
    pub how_to_pay: String,
    /// "{n} day" and "{n} days": how late an invoice is.
    pub day: String,
    pub days: String,
    /// Serbian's third form, for 2 to 4 (not 12 to 14), which also makes 21, 31 take `day`; none
    /// in English.
    pub days_few: String,
}

impl StatementLabels {
    /// "1 day", "5 days"; Serbian "1 dan", "3 dana", "5 dana".
    pub fn late(&self, n: i64) -> String {
        let (tens, ones) = (n % 100, n % 10);
        // Languages with a few-form (Serbian) say 21 like 1; English says only 1 that way.
        let one = if self.days_few.is_empty() {
            n == 1
        } else {
            ones == 1 && tens != 11
        };
        let word = if one {
            &self.day
        } else if (2..=4).contains(&ones) && !(12..=14).contains(&tens) && !self.days_few.is_empty()
        {
            &self.days_few
        } else {
            &self.days
        };
        word.replace("{n}", &n.to_string())
    }
}

/// Both kinds of words for one language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Words {
    #[serde(flatten)]
    pub invoice: Labels,
    pub statement: StatementLabels,
}

fn s(t: &str) -> String {
    t.to_owned()
}

pub fn english() -> Words {
    Words {
        invoice: Labels {
            invoice: s("INVOICE"),
            draft: s("DRAFT"),
            number: s("Invoice no."),
            issue_date: s("Date of issue"),
            supply_date: s("Date of supply"),
            period: s("Service period"),
            due_date: s("Due date"),
            from: s("FROM"),
            to: s("TO"),
            description: s("Description"),
            quantity: s("Qty"),
            unit: s("Unit"),
            rate: s("Rate"),
            tax: s("Tax"),
            amount: s("Amount"),
            subtotal: s("Subtotal"),
            total: s("TOTAL"),
            payment: s("Payment details"),
            reference: s("Reference"),
            tax_summary: s("Tax"),
            vat: s("VAT"),
            no_vat: s("No VAT"),
            on: s("on"),
            corrects: s("Corrects invoice"),
            quote: s("QUOTE"),
            quote_number: s("Quote no."),
            valid_until: s("Valid until"),
            credit_note: s("CREDIT NOTE"),
            credit_note_number: s("Credit note no."),
        },
        statement: StatementLabels {
            title: s("STATEMENT"),
            open_on: s("Open invoices on"),
            from: s("From"),
            to: s("To"),
            invoice: s("Invoice"),
            issued: s("Issued"),
            due: s("Due"),
            total: s("Total"),
            owed: s("Still owed"),
            late: s("Late"),
            owed_in_all: s("Owed in all"),
            of_that_late: s("Of that, late"),
            how_to_pay: s("How to pay"),
            day: s("{n} day"),
            days: s("{n} days"),
            days_few: String::new(),
        },
    }
}

/// Serbian, Latin script.
pub fn serbian() -> Words {
    Words {
        invoice: Labels {
            invoice: s("FAKTURA"),
            draft: s("NACRT"),
            number: s("Broj fakture"),
            issue_date: s("Datum izdavanja"),
            supply_date: s("Datum prometa"),
            period: s("Period usluge"),
            due_date: s("Rok plaćanja"),
            from: s("IZDAVALAC"),
            to: s("PRIMALAC"),
            description: s("Opis"),
            quantity: s("Kol."),
            unit: s("Jed."),
            rate: s("Cena"),
            tax: s("PDV"),
            amount: s("Iznos"),
            subtotal: s("Osnovica"),
            total: s("UKUPNO"),
            payment: s("Podaci za plaćanje"),
            reference: s("Poziv na broj"),
            tax_summary: s("Porez"),
            vat: s("PDV"),
            no_vat: s("Bez PDV-a"),
            on: s("na"),
            corrects: s("Ispravlja fakturu"),
            quote: s("PONUDA"),
            quote_number: s("Broj ponude"),
            valid_until: s("Važi do"),
            credit_note: s("KNJIŽNO ODOBRENJE"),
            credit_note_number: s("Broj odobrenja"),
        },
        statement: StatementLabels {
            title: s("IZVOD OTVORENIH STAVKI"),
            open_on: s("Otvorene fakture na dan"),
            from: s("Izdavalac"),
            to: s("Primalac"),
            invoice: s("Faktura"),
            issued: s("Izdata"),
            due: s("Dospeva"),
            total: s("Ukupno"),
            owed: s("Preostalo"),
            late: s("Kasni"),
            owed_in_all: s("Ukupno dugovanje"),
            of_that_late: s("Od toga dospelo"),
            how_to_pay: s("Podaci za plaćanje"),
            day: s("{n} dan"),
            days: s("{n} dana"),
            days_few: s("{n} dana"),
        },
    }
}

/// The built-in words for `language`: Serbian for Serbian (Latin), else English.
pub fn built_in(language: &str) -> Words {
    if language::is_serbian(language) {
        serbian()
    } else {
        english()
    }
}

/// `language`'s words: the built-in ones, with the vault's labels file over them.
pub fn words(vault: &Vault, language: &str) -> Result<Words> {
    let base = built_in(language);
    for code in language::file_codes(language) {
        let Ok(path) = VaultPath::new(&format!("{LABELS_DIR}/{code}.toml")) else {
            continue;
        };
        let Some(text) = vault.store().read(&path)? else {
            continue;
        };
        return overlay(base, path.as_str(), &text);
    }
    Ok(base)
}

/// `base` with every word `text` (a labels file) gives in its place.
fn overlay(base: Words, path: &str, text: &str) -> Result<Words> {
    let invalid = |message: String| VaultError::Invalid {
        path: path.to_owned(),
        message,
    };
    let file: toml::Table = text.parse().map_err(|e: toml::de::Error| {
        invalid(format!("This labels file can't be read: {}", e.message()))
    })?;
    let mut value = serde_json::to_value(&base).map_err(|e| invalid(e.to_string()))?;
    let put = |target: &mut serde_json::Value, table: &toml::Table| -> Result<()> {
        for (key, v) in table {
            if key == "statement" {
                continue;
            }
            if target.get(key).is_none() {
                continue; // not a word the PDF has: left alone, as unknown keys are
            }
            let Some(word) = v.as_str() else {
                return Err(invalid(format!("\"{key}\" should be text, in quotes.")));
            };
            target[key] = serde_json::Value::String(word.to_owned());
        }
        Ok(())
    };
    put(&mut value, &file)?;
    if let Some(statement) = file.get("statement") {
        let Some(table) = statement.as_table() else {
            return Err(invalid("[statement] should be a table of words.".into()));
        };
        put(&mut value["statement"], table)?;
    }
    serde_json::from_value(value).map_err(|e| invalid(e.to_string()))
}

/// The language for Typst's `lang`: its first part when that is 2 or 3 letters, else `en`.
pub fn typst_lang(language: &str) -> String {
    let base = language::code(language);
    let base = base.split('-').next().unwrap_or_default();
    if (2..=3).contains(&base.len()) && base.chars().all(|c| c.is_ascii_lowercase()) {
        base.to_owned()
    } else {
        "en".into()
    }
}
