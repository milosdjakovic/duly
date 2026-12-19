//! What a template gets: the invoice as one JSON object (`/data.json`), with every amount and date
//! already written out, so templates only lay text out and never round or format. Fields are added
//! freely; renaming or removing one needs a decision and a new `version` (users own templates).

use serde::Serialize;

use crate::invoices::compute::Computed;
use crate::language::Style;
use crate::model::{Invoice, InvoiceBlock, Labeled};

/// The data's shape version; templates can check it.
pub const VERSION: u32 = 1;

/// Where blocks print, in page order (docs/architecture/pdf.md).
pub const PLACEMENTS: [&str; 6] = [
    "from",
    "to",
    "before_lines",
    "after_lines",
    "payment",
    "footer",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Data {
    pub version: u32,
    /// "simple" (description and amount) or "detailed" (quantity, unit, rate, tax, amount).
    pub mode: String,
    /// A draft's PDF says so across the page; its number is the one it would get.
    pub draft: bool,
    /// The page's paper, a Typst paper name (`a4`, `us-letter`): `#set page(paper: d.paper)`.
    pub paper: String,
    /// The language for Typst's `lang` (`en`, `sr`): `#set text(lang: d.language)`.
    pub language: String,
    pub labels: Labels,
    pub number: String,
    pub issue_date: String,
    /// Printed only when it differs from the issue date (or there is a period).
    pub supply_date: Option<String>,
    pub period: Option<String>,
    pub due_date: Option<String>,
    /// For a credit note: the number of the invoice it corrects.
    pub corrects: Option<String>,
    pub currency: String,
    pub from: Party,
    pub to: Party,
    /// The logo's file name for `image()`, when the company has one.
    pub logo: Option<String>,
    pub lines: Vec<Line>,
    pub tax_summary: Vec<TaxRow>,
    pub subtotal: String,
    pub tax: String,
    pub total: String,
    /// The bank account's fields.
    pub payment: Vec<Field>,
    /// The tax codes' notes, each once.
    pub tax_notes: Vec<String>,
    pub notes: Option<String>,
    /// Blocks by placement (`from`, `to`, `before_lines`, `after_lines`, `payment`, `footer`).
    pub blocks: std::collections::BTreeMap<String, Vec<Block>>,
}

pub use super::labels::Labels;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Field {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Party {
    pub name: String,
    pub address: Vec<String>,
    pub ids: Vec<Field>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub description: String,
    pub quantity: Option<String>,
    pub unit: Option<String>,
    pub rate: Option<String>,
    /// "20%", or none when no tax code applies.
    pub tax: Option<String>,
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaxRow {
    /// "VAT 20% on 1,000.00", "No VAT (O) on 1,450.00", from `labels`; templates can word
    /// their own from `category` and `rate`.
    pub label: String,
    /// The tax category (UNCL 5305), e.g. "S", "O", "AE".
    pub category: String,
    /// "20%".
    pub rate: String,
    pub base: String,
    pub tax: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Block {
    pub heading: Option<String>,
    pub text: Option<String>,
    pub fields: Vec<Field>,
}

/// "1,234.50" in the currency's minor units (ISO 4217), as the app's own messages write it.
pub fn money(minor: i64, currency: &str) -> String {
    crate::language::Numbers::of_language("en").amount(minor, currency)
}

/// "20%", "5.5%".
fn percent(rate_bp: u32) -> String {
    let whole = rate_bp / 100;
    match rate_bp % 100 {
        0 => format!("{whole}%"),
        r if r % 10 == 0 => format!("{whole}.{}%", r / 10),
        r => format!("{whole}.{r:02}%"),
    }
}

fn quantity(q: f64) -> String {
    let text = format!("{q:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn fields(list: &[Labeled]) -> Vec<Field> {
    list.iter()
        .map(|f| Field {
            label: f.label.clone(),
            value: f.value.clone(),
        })
        .collect()
}

fn party(p: &crate::model::Party) -> Party {
    Party {
        name: p.name.clone(),
        address: p.address.clone(),
        ids: fields(&p.ids),
        email: p.email.clone(),
    }
}

fn block(b: &InvoiceBlock) -> Block {
    Block {
        heading: b.heading.clone().filter(|t| !t.trim().is_empty()),
        text: b.text.clone().filter(|t| !t.trim().is_empty()),
        fields: fields(&b.fields),
    }
}

pub struct Source<'a> {
    pub invoice: &'a Invoice,
    pub computed: &'a Computed,
    /// The language, date and number formats it prints in.
    pub style: &'a Style,
    /// The words in that language.
    pub labels: &'a Labels,
    pub mode: &'a str,
    pub logo: Option<&'a str>,
}

pub fn build(s: &Source) -> Data {
    let c = s.computed;
    let currency = c.currency.clone().unwrap_or_default();
    let n = &s.style.numbers;
    let money = |minor: i64| n.amount(minor, &currency);
    let percent = |bp: u32| n.decimal(&percent(bp));
    let day = |iso: &str| s.style.iso(iso);
    let period = s
        .invoice
        .period
        .as_ref()
        .map(|p| format!("{} – {}", day(&p.start), day(&p.end)));
    let supply_date =
        (c.supply_date != c.issue_date || period.is_some()).then(|| day(&c.supply_date));

    let lines = c
        .lines
        .iter()
        .map(|l| Line {
            description: l.description.clone(),
            quantity: l.quantity.map(|q| n.decimal(&quantity(q))),
            unit: l.unit.clone().filter(|u| !u.trim().is_empty()),
            rate: l.rate.map(money),
            tax: l.tax.as_ref().and_then(|t| t.rate_bp).map(percent),
            amount: money(l.amount),
        })
        .collect();

    let mut labels = s.labels.clone();
    let credit_note = s.invoice.is_credit_note();
    if credit_note {
        labels.invoice = labels.credit_note.clone();
        labels.number = labels.credit_note_number.clone();
    }
    // A quote asks for nothing yet: valid until a day, and no bank details (#7).
    let quote = s.invoice.is_quote();
    if quote {
        labels.invoice = labels.quote.clone();
        labels.number = labels.quote_number.clone();
        labels.due_date = labels.valid_until.clone();
    }
    let mut tax_notes: Vec<String> = Vec::new();
    let tax_summary = c
        .tax_summary
        .iter()
        .map(|t| {
            if let Some(note) = t.note.as_deref().map(str::trim).filter(|n| !n.is_empty())
                && !tax_notes.iter().any(|n| n == note)
            {
                tax_notes.push(note.to_owned());
            }
            let name = if t.tax == 0 && t.rate_bp == 0 {
                format!("{} ({})", labels.no_vat, t.category)
            } else {
                format!("{} {}", labels.vat, percent(t.rate_bp))
            };
            TaxRow {
                label: format!("{name} {} {}", labels.on, money(t.base)),
                category: t.category.clone(),
                rate: percent(t.rate_bp),
                base: money(t.base),
                tax: money(t.tax),
            }
        })
        .collect();

    let mut blocks: std::collections::BTreeMap<String, Vec<Block>> = PLACEMENTS
        .iter()
        .map(|p| ((*p).to_owned(), Vec::new()))
        .collect();
    let mut ordered: Vec<&InvoiceBlock> = c.blocks.iter().collect();
    ordered.sort_by_key(|b| b.order.unwrap_or(0));
    for b in ordered {
        let at = b
            .placement
            .as_deref()
            .filter(|p| PLACEMENTS.contains(p))
            .unwrap_or("after_lines");
        blocks.entry(at.to_owned()).or_default().push(block(b));
    }

    Data {
        version: VERSION,
        mode: if s.mode == "detailed" {
            "detailed"
        } else {
            "simple"
        }
        .to_owned(),
        draft: s.invoice.is_draft(),
        paper: c.paper.clone(),
        language: super::labels::typst_lang(&s.style.language),
        labels,
        number: c.number.clone().unwrap_or_default(),
        issue_date: day(&c.issue_date),
        supply_date,
        period,
        // Nothing is due on a credit note.
        due_date: c.due_date.as_deref().filter(|_| !credit_note).map(day),
        corrects: s.invoice.credits.clone().filter(|_| credit_note),
        currency: currency.clone(),
        from: party(&c.from),
        to: party(&c.to),
        logo: s.logo.map(str::to_owned),
        lines,
        tax_summary,
        subtotal: money(c.totals.subtotal),
        tax: money(c.totals.tax),
        total: money(c.totals.total),
        // Nothing is paid on a credit note or a quote: no bank details.
        payment: if credit_note || quote {
            Vec::new()
        } else {
            fields(&c.from.payment)
        },
        tax_notes,
        notes: s.invoice.notes.clone().filter(|n| !n.trim().is_empty()),
        blocks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_written_in_the_currencys_minor_units() {
        assert_eq!(money(145000, "EUR"), "1,450.00");
        assert_eq!(money(-5, "EUR"), "-0.05");
        assert_eq!(money(1234567, "JPY"), "1,234,567");
        assert_eq!(money(2500, "KWD"), "2.500");
        assert_eq!(money(100000000, "RSD"), "1,000,000.00");
    }

    #[test]
    fn rates_and_quantities_read_naturally() {
        assert_eq!(percent(2000), "20%");
        assert_eq!(percent(550), "5.5%");
        assert_eq!(percent(1225), "12.25%");
        assert_eq!(quantity(1.0), "1");
        assert_eq!(quantity(2.5), "2.5");
        assert_eq!(quantity(0.125), "0.125");
    }
}
