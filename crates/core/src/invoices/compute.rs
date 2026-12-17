//! What an invoice shows, from the invoice and the records it draws on. Pure: no files, no clock
//! (today is passed in). A draft follows the records; an issued invoice shows its own snapshot.

use chrono::{Days, NaiveDate};
use serde::Serialize;

use crate::blocks::InvoiceFacts as BlockFacts;
use crate::model::{
    Block, Client, CountryGroups, Identity, Invoice, InvoiceBlock, Labeled, Line, LineTax, Party,
    ServiceList, TaxCode, TaxFile, TaxSummary, Totals, VaultSettings,
};
use crate::model::{DEFAULT_PAPER, paper_or_default};
use crate::placeholders::{Facts, InvoiceFacts, Use};

/// The records behind one invoice. Leave out what doesn't exist.
#[derive(Debug, Clone, Copy)]
pub struct Records<'a> {
    pub settings: &'a VaultSettings,
    pub identity: Option<(&'a str, &'a Identity)>,
    pub client: Option<(&'a str, &'a Client)>,
    pub tax: &'a TaxFile,
    pub services: &'a ServiceList,
    pub blocks: &'a [(String, Block)],
    pub groups: &'a CountryGroups,
}

/// Everything the editor shows besides what was typed. Amounts are minor units of `currency`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, specta::Type)]
pub struct Computed {
    /// The invoice's number; for a draft, the one it would get if sent now (none while the
    /// series needs an answer first, decision 0022).
    pub number: Option<String>,
    pub identity: Option<String>,
    pub client: Option<String>,
    pub currency: Option<String>,
    pub issue_date: String,
    pub supply_date: String,
    pub due_date: Option<String>,
    pub from: Party,
    pub to: Party,
    /// The PDF's paper, a Typst paper name: an issued invoice's own, a draft's company's.
    pub paper: String,
    /// The invoice's lines with their amounts and tax worked out.
    pub lines: Vec<Line>,
    /// In print order.
    pub blocks: Vec<InvoiceBlock>,
    pub tax_summary: Vec<TaxSummary>,
    pub totals: Totals,
    /// Things to check before sending; nothing is changed for the user.
    pub warnings: Vec<String>,
}

/// Categories (UNCL 5305) under which no VAT is charged; their notes say so.
const NOT_CHARGED: [&str; 5] = ["E", "AE", "K", "G", "O"];

/// How long a new quote is valid for, in days after its issue date (#7).
pub const QUOTE_DAYS: u64 = 30;

pub fn compute(inv: &Invoice, r: &Records, today: NaiveDate) -> Computed {
    let issued = !inv.is_draft();
    let mut warnings = Vec::new();
    let currency = currency(inv, r);
    let issue = inv.issue_date.as_deref().and_then(date).unwrap_or(today);
    let supply = inv
        .supply_date
        .as_deref()
        .and_then(date)
        .or_else(|| inv.period.as_ref().and_then(|p| date(&p.end)))
        .unwrap_or(issue);
    let due = match inv.due_date.as_deref() {
        // A quote has no due date: it is valid until a day, 30 days on to start with (#7).
        _ if inv.is_quote() => Some(
            inv.valid_until
                .clone()
                .filter(|d| !d.trim().is_empty())
                .unwrap_or_else(|| iso(issue + chrono::Days::new(QUOTE_DAYS))),
        ),
        Some(d) => Some(d.to_owned()),
        // A numbered invoice keeps what it was given, even no due date.
        None if issued => None,
        None => match due_date(issue, r) {
            Ok(d) => d.map(iso),
            Err(w) => {
                warnings.push(w);
                None
            }
        },
    };

    let lines: Vec<Line> = inv
        .lines
        .iter()
        .map(|l| {
            let mut l = l.clone();
            if let (Some(q), Some(rate)) = (l.quantity, l.rate) {
                l.amount = line_amount(q, rate);
            }
            l.tax = line_tax(&l, inv.tax.as_deref(), issued, r);
            l
        })
        .collect();

    let paper = match (&inv.snapshot, issued) {
        (Some(s), true) => paper_or_default(s.paper.as_deref()),
        _ => r.identity.map_or(DEFAULT_PAPER, |(_, i)| i.paper()),
    }
    .to_owned();
    let (from, to, blocks) = match (&inv.snapshot, issued) {
        (Some(s), true) => (s.from.clone(), s.to.clone(), sorted(inv.blocks.clone())),
        _ => {
            let (from, w) = from_party(r, currency.as_deref());
            warnings.extend(w);
            let rendered = render_blocks(inv, r, currency.as_deref(), issue, due.as_deref());
            (from, to_party(r), rendered)
        }
    };

    let tax_summary = summary(&lines, r.tax, &inv.tax_summary, issued);
    let subtotal = lines.iter().map(|l| l.amount).sum();
    let tax: i64 = tax_summary.iter().map(|s| s.tax).sum();
    if let Some(w) = contradiction(&lines, r.tax, &tax_summary) {
        warnings.push(w);
    }
    if r.client.is_none() && inv.client.is_some() {
        warnings.push(format!(
            "The client \"{}\" isn't in the vault any more.",
            inv.client.as_deref().unwrap_or_default()
        ));
    }

    Computed {
        number: None,
        identity: r.identity.map(|(s, _)| s.to_owned()),
        client: r.client.map(|(s, _)| s.to_owned()),
        currency,
        issue_date: iso(issue),
        supply_date: iso(supply),
        due_date: due,
        from,
        to,
        paper,
        lines,
        blocks,
        tax_summary,
        totals: Totals {
            subtotal,
            tax,
            total: subtotal + tax,
            ..Default::default()
        },
        warnings,
    }
}

/// The invoice's, else the client's, else the company's default.
pub fn currency(inv: &Invoice, r: &Records) -> Option<String> {
    let pick = |v: Option<&String>| v.map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty());
    pick(inv.currency.as_ref())
        .or_else(|| pick(r.client.and_then(|(_, c)| c.currency.as_ref())))
        .or_else(|| pick(r.identity.and_then(|(_, i)| i.default_currency.as_ref())))
}

/// Quantity (up to 3 decimals) × rate, rounded half away from zero.
pub fn line_amount(quantity: f64, rate: i64) -> i64 {
    let milli = (quantity * 1000.0).round() as i128;
    div_round(milli * i128::from(rate), 1000)
}

fn div_round(n: i128, d: i128) -> i64 {
    let q = (n.abs() * 2 + d) / (2 * d);
    (if n < 0 { -q } else { q }) as i64
}

/// The issue date plus the first terms set: the client's, the company's, the vault's.
/// `Err`: terms the app can't read (shown as a warning; the due date is typed instead).
pub fn due_date(issue: NaiveDate, r: &Records) -> Result<Option<NaiveDate>, String> {
    let terms = r
        .client
        .and_then(|(_, c)| c.terms.as_ref())
        .or_else(|| r.identity.and_then(|(_, i)| i.terms.as_ref()))
        .or(r.settings.terms.as_ref());
    let Some(t) = terms else { return Ok(None) };
    match t.kind.as_str() {
        "net" => Ok(issue.checked_add_days(Days::new(u64::from(t.days.unwrap_or(0))))),
        "on_receipt" => Ok(Some(issue)),
        other => Err(format!(
            "Payment terms \"{other}\" aren't known to the app; type the due date."
        )),
    }
}

/// An issued line keeps its tax as it was, even none; a code chosen on it since is looked up.
/// Otherwise the code named on the line, the invoice's, its service's, the client's, the
/// company's (for home or abroad), then the rules (decisions 0020, 0026).
fn line_tax(line: &Line, invoice_tax: Option<&str>, issued: bool, r: &Records) -> Option<LineTax> {
    if issued && line.tax.as_ref().is_none_or(|t| t.category.is_some()) {
        return line.tax.clone();
    }
    let service_tax = line
        .service
        .as_deref()
        .and_then(|s| r.services.services.iter().find(|x| x.slug == s))
        .and_then(|s| s.tax.as_deref());
    let code = crate::tax::resolve(
        r.tax,
        &[
            line.tax.as_ref().map(|t| t.code.as_str()),
            invoice_tax,
            service_tax,
            r.client.and_then(|(_, c)| c.tax.as_deref()),
            r.identity
                .and_then(|(_, i)| i.tax_for(r.client.and_then(|(_, c)| c.country.as_deref()))),
        ],
        r.client.and_then(|(_, c)| c.country.as_deref()),
        r.identity.map(|(s, _)| s),
    )?;
    Some(LineTax {
        code: code.id.clone(),
        category: Some(code.category.clone()),
        rate_bp: Some(code.rate()),
        extra: line
            .tax
            .as_ref()
            .map(|t| t.extra.clone())
            .unwrap_or_default(),
    })
}

/// One row per category and rate, in the order lines first use them; tax on each row's base,
/// rounded once. An issued invoice keeps the notes it printed.
fn summary(lines: &[Line], file: &TaxFile, stored: &[TaxSummary], issued: bool) -> Vec<TaxSummary> {
    let mut rows: Vec<TaxSummary> = Vec::new();
    let mut codes: Vec<Vec<String>> = Vec::new();
    for line in lines {
        let Some(t) = &line.tax else { continue };
        let category = t.category.clone().unwrap_or_default();
        let rate = t.rate_bp.unwrap_or(0);
        let i = match rows
            .iter()
            .position(|r| r.category == category && r.rate_bp == rate)
        {
            Some(i) => i,
            None => {
                rows.push(TaxSummary {
                    category,
                    rate_bp: rate,
                    ..Default::default()
                });
                codes.push(Vec::new());
                rows.len() - 1
            }
        };
        rows[i].base += line.amount;
        if !codes[i].contains(&t.code) {
            codes[i].push(t.code.clone());
        }
    }
    for (row, ids) in rows.iter_mut().zip(&codes) {
        row.tax = div_round(i128::from(row.base) * i128::from(row.rate_bp), 10_000);
        let kept = stored
            .iter()
            .find(|s| issued && s.category == row.category && s.rate_bp == row.rate_bp);
        if let Some(s) = kept {
            row.note = s.note.clone();
            row.exemption_code = s.exemption_code.clone();
            row.extra = s.extra.clone();
            continue;
        }
        let found: Vec<&TaxCode> = ids.iter().filter_map(|id| file.code(id)).collect();
        let mut notes: Vec<String> = Vec::new();
        for n in found.iter().filter_map(|c| c.note.as_deref()) {
            let n = n.trim();
            if !n.is_empty() && !notes.iter().any(|x| x == n) {
                notes.push(n.to_owned());
            }
        }
        row.note = (!notes.is_empty()).then(|| notes.join("\n"));
        row.exemption_code = found.iter().find_map(|c| c.exemption_code.clone());
    }
    rows
}

/// INV-06: VAT is charged on some lines while a note on the invoice says it isn't.
fn contradiction(lines: &[Line], file: &TaxFile, rows: &[TaxSummary]) -> Option<String> {
    let charged = rows.iter().find(|r| r.rate_bp > 0)?;
    let silent = rows
        .iter()
        .find(|r| NOT_CHARGED.contains(&r.category.as_str()) && r.note.is_some())?;
    let label = lines
        .iter()
        .filter_map(|l| l.tax.as_ref())
        .find(|t| t.category.as_deref() == Some(silent.category.as_str()))
        .map(|t| {
            file.code(&t.code)
                .map_or(t.code.clone(), |c| c.label.clone())
        })
        .unwrap_or_default();
    Some(format!(
        "Some lines charge VAT at {}, but the note of \"{label}\" says VAT isn't charged. Check the tax on each line.",
        percent(charged.rate_bp)
    ))
}

fn percent(bp: u32) -> String {
    let whole = format!("{}.{:02}", bp / 100, bp % 100);
    format!("{} %", whole.trim_end_matches('0').trim_end_matches('.'))
}

fn from_party(r: &Records, currency: Option<&str>) -> (Party, Vec<String>) {
    let mut warnings = Vec::new();
    let Some((_, i)) = r.identity else {
        return (
            Party::default(),
            vec!["No company bills this invoice.".into()],
        );
    };
    let payment = account(i, currency);
    if payment.is_none() && !i.payment_accounts.is_empty() {
        warnings.push(format!(
            "{} has no bank account for {}.",
            i.display_name.as_deref().unwrap_or(&i.name),
            currency.unwrap_or("this currency")
        ));
    }
    let party = Party {
        name: i.name.clone(),
        country: i.country.clone(),
        address: i.address.clone(),
        ids: i.ids.clone(),
        email: i.email.clone(),
        payment: payment.unwrap_or_default(),
        ..Default::default()
    };
    (party, warnings)
}

/// The first account that takes the currency, else the first that names none.
pub fn account(i: &Identity, currency: Option<&str>) -> Option<Vec<Labeled>> {
    let takes = |c: &String| currency.is_some_and(|x| c.eq_ignore_ascii_case(x));
    i.payment_accounts
        .iter()
        .find(|a| a.currencies.iter().any(takes))
        .or_else(|| i.payment_accounts.iter().find(|a| a.currencies.is_empty()))
        .map(|a| a.fields.clone())
}

fn to_party(r: &Records) -> Party {
    let Some((_, c)) = r.client else {
        return Party::default();
    };
    Party {
        name: c.name.clone(),
        country: c.country.clone(),
        address: c.address.clone(),
        ids: c.ids.clone(),
        ..Default::default()
    }
}

/// The blocks a draft gets now, their text rendered, plus the text written on it; print order.
fn render_blocks(
    inv: &Invoice,
    r: &Records,
    currency: Option<&str>,
    issue: NaiveDate,
    due: Option<&str>,
) -> Vec<InvoiceBlock> {
    let facts = BlockFacts {
        identity: r.identity.map(|(s, _)| s),
        client: r.client,
        currency,
        tags: &inv.tags,
        kind: inv.kind.as_deref(),
        add: &inv.add_blocks,
        exclude: &inv.exclude_blocks,
    };
    let chosen = crate::blocks::choose(r.blocks, r.groups, &facts);
    let invoice = InvoiceFacts {
        issue_date: Some(issue),
        due_date: due.and_then(date),
        ..Default::default()
    };
    let period = inv
        .period
        .as_ref()
        .and_then(|p| Some((date(&p.start)?, date(&p.end)?)));
    let context = Facts {
        settings: r.settings,
        identity: r.identity,
        client: r.client,
        invoice: Some(&invoice),
        period,
        vault_dir: None,
    }
    .context(Use::Text);
    let render = |t: &Option<String>| t.as_ref().map(|t| context.render(t).text);
    let mut out: Vec<InvoiceBlock> = chosen
        .blocks
        .iter()
        .map(|c| InvoiceBlock {
            slug: c.slug.clone(),
            placement: c.block.placement.clone(),
            order: c.block.order,
            heading: render(&c.block.heading),
            text: render(&c.block.text),
            fields: c
                .block
                .fields
                .iter()
                .map(|f| Labeled {
                    label: f.label.clone(),
                    value: context.render(&f.value).text,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })
        .collect();
    out.extend(inv.blocks.iter().filter(|b| b.slug.is_empty()).cloned());
    sorted(out)
}

fn sorted(mut blocks: Vec<InvoiceBlock>) -> Vec<InvoiceBlock> {
    let place = |b: &InvoiceBlock| {
        let p = b.placement.as_deref().unwrap_or("after_lines");
        crate::model::PLACEMENTS
            .iter()
            .position(|x| *x == p)
            .unwrap_or(crate::model::PLACEMENTS.len())
    };
    blocks.sort_by_key(|b| (place(b), b.order.unwrap_or(0)));
    blocks
}

pub fn date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

pub fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}
