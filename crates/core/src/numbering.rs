//! Invoice numbers (decision 0022): a series is (company, prefix, issue year); the next number is
//! the highest seq in the series + 1, made with the pattern of the series' first number. Pure: the
//! issued invoices are passed in.

use chrono::{Datelike, NaiveDate};
use serde::Serialize;

use crate::model::{Client, Identity, InvoiceNumbering, VaultSettings};
use crate::placeholders::{Facts, InvoiceFacts, Use};

/// An invoice already numbered, as far as numbering cares.
#[derive(Debug, Clone, PartialEq)]
pub struct Issued {
    pub identity: String,
    pub number: String,
    pub numbering: Option<InvoiceNumbering>,
    pub issue_date: Option<NaiveDate>,
}

/// Where the first number of a series starts and how it reads (asked once per series).
#[derive(Debug, Clone, PartialEq, serde::Deserialize, specta::Type)]
pub struct FirstNumber {
    pub seq: u32,
    pub pattern: String,
    pub seq_padding: Option<u32>,
}

/// A way the first number can read, shown with an example.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Format {
    pub pattern: String,
    pub seq_padding: Option<u32>,
    /// The series' first number in this format, e.g. `XT-01/26`.
    pub example: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct Planned {
    pub number: String,
    pub numbering: InvoiceNumbering,
}

/// Why a number can't be given yet.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Need {
    /// The company counts per client and this client has no prefix.
    Prefix { client: String },
    /// No number in this series yet: where it starts and how it reads.
    First {
        prefix: String,
        year: i32,
        formats: Vec<Format>,
        /// What was wrong with the answer given, if one was.
        problem: Option<String>,
    },
    /// The series' last invoice is dated later (numbers follow issue dates, decision 0018).
    Earlier { number: String, date: String },
    /// The number exists already.
    Taken { number: String },
}

/// Whose counter, and its prefix: the client's when the client or its company counts per client.
pub fn series_prefix(identity: &Identity, client: Option<&Client>) -> (bool, Option<String>) {
    let own = identity.numbering.as_ref();
    let theirs = client.and_then(|c| c.numbering.as_ref());
    let per_client = theirs
        .and_then(|n| n.scope.as_deref())
        .or(own.and_then(|n| n.scope.as_deref()))
        == Some("client");
    let source = if per_client { theirs } else { own };
    let prefix = source
        .and_then(|n| n.prefix.as_deref())
        .map(|p| p.trim().to_uppercase())
        .filter(|p| !p.is_empty());
    (per_client, prefix)
}

/// The company's pattern and padding, else the default for its scope.
fn default_format(identity: &Identity, per_client: bool) -> (String, Option<u32>) {
    let n = identity.numbering.as_ref();
    match n
        .and_then(|n| n.pattern.clone())
        .filter(|p| !p.trim().is_empty())
    {
        Some(p) => (p, n.and_then(|n| n.seq_padding)),
        None if per_client => ("{{prefix}}-{{seq}}/{{yy}}".into(), Some(2)),
        None => ("{{identity.prefix}}-{{seq}}/{{year}}".into(), None),
    }
}

/// The number an invoice issued on `issue` gets.
#[allow(clippy::too_many_arguments)]
pub fn plan(
    settings: &VaultSettings,
    identity: (&str, &Identity),
    client: Option<(&str, &Client)>,
    issue: NaiveDate,
    issued: &[Issued],
    first: Option<&FirstNumber>,
) -> Result<Planned, Need> {
    let (slug, company) = identity;
    let (per_client, prefix) = series_prefix(company, client.map(|(_, c)| c));
    if per_client && prefix.is_none() {
        return Err(Need::Prefix {
            client: client.map(|(_, c)| c.name.clone()).unwrap_or_default(),
        });
    }
    let prefix = prefix.unwrap_or_default();
    let yearly = company.numbering.as_ref().and_then(|n| n.reset.as_deref()) != Some("never");
    let year = issue.year();
    let series: Vec<(&Issued, &InvoiceNumbering)> = issued
        .iter()
        .filter(|i| i.identity == slug)
        .filter_map(|i| Some((i, i.numbering.as_ref()?)))
        .filter(|(_, n)| n.prefix.eq_ignore_ascii_case(&prefix) && (!yearly || n.year == year))
        .collect();

    if let Some((last, _)) = series
        .iter()
        .filter(|(i, _)| i.issue_date.is_some_and(|d| d > issue))
        .max_by_key(|(i, _)| i.issue_date)
    {
        return Err(Need::Earlier {
            number: last.number.clone(),
            date: last.issue_date.map(|d| d.to_string()).unwrap_or_default(),
        });
    }

    // The formats offered for a new series' first number, and why an answer was refused.
    let ask = |problem: Option<String>| {
        let mut formats: Vec<Format> = Vec::new();
        let (p, pad) = default_format(company, per_client);
        for (pattern, seq_padding) in [
            (p, pad),
            ("{{prefix}}-{{seq}}/{{yy}}".into(), Some(2)),
            ("{{prefix}}-{{seq}}/{{year}}".into(), Some(2)),
        ] {
            if formats.iter().any(|f| f.pattern == pattern) {
                continue;
            }
            let example = render(
                settings,
                identity,
                client,
                &prefix,
                1,
                &pattern,
                seq_padding,
                issue,
            );
            formats.push(Format {
                pattern,
                seq_padding,
                example,
            });
        }
        Need::First {
            prefix: prefix.clone(),
            year,
            formats,
            problem,
        }
    };

    let (seq, pattern, padding) = match series.iter().min_by_key(|(_, n)| n.seq) {
        Some((_, first_of_series)) => (
            series.iter().map(|(_, n)| n.seq).max().unwrap_or(0) + 1,
            first_of_series.pattern.clone(),
            first_of_series.seq_padding,
        ),
        None => match first {
            Some(f) => {
                let rendered = render_full(
                    settings,
                    identity,
                    client,
                    &prefix,
                    1,
                    &f.pattern,
                    f.seq_padding,
                    issue,
                );
                if let Some(problem) = pattern_problem(&f.pattern, &rendered, yearly, per_client) {
                    return Err(ask(Some(problem)));
                }
                (f.seq.max(1), f.pattern.clone(), f.seq_padding)
            }
            None => return Err(ask(None)),
        },
    };

    let number = render(
        settings, identity, client, &prefix, seq, &pattern, padding, issue,
    );
    if issued
        .iter()
        .any(|i| i.identity == slug && i.number.eq_ignore_ascii_case(&number))
    {
        return Err(Need::Taken { number });
    }
    Ok(Planned {
        number,
        numbering: InvoiceNumbering {
            prefix,
            year,
            seq,
            pattern,
            seq_padding: padding,
            ..Default::default()
        },
    })
}

/// How a quote's number reads when the company doesn't say (#7).
pub const QUOTE_PATTERN: &str = "Q-{{seq}}/{{year}}";

/// A quote's number (#7): its own series per company, and per year unless the company's numbers
/// never reset; `Q-01/2026`, or as the company's `quote_pattern` reads. Never asks: the series
/// starts at 1, and a number already given is skipped.
pub fn plan_quote(
    settings: &VaultSettings,
    identity: (&str, &Identity),
    client: Option<(&str, &Client)>,
    issue: NaiveDate,
    quotes: &[Issued],
) -> Planned {
    let (slug, company) = identity;
    let own = company.numbering.as_ref();
    let (pattern, padding) = match own
        .and_then(|n| n.quote_pattern.clone())
        .filter(|p| !p.trim().is_empty())
    {
        Some(p) => (p, None),
        None => (QUOTE_PATTERN.to_owned(), Some(2)),
    };
    let yearly = own.and_then(|n| n.reset.as_deref()) != Some("never");
    let year = issue.year();
    let prefix = series_prefix(company, client.map(|(_, c)| c))
        .1
        .unwrap_or_default();
    let ours = || quotes.iter().filter(|q| q.identity == slug);
    let mut seq = ours()
        .filter_map(|q| q.numbering.as_ref())
        .filter(|n| !yearly || n.year == year)
        .map(|n| n.seq)
        .max()
        .unwrap_or(0)
        + 1;
    loop {
        let number = render(
            settings, identity, client, &prefix, seq, &pattern, padding, issue,
        );
        if !ours().any(|q| q.number.eq_ignore_ascii_case(&number)) {
            return Planned {
                number,
                numbering: InvoiceNumbering {
                    prefix,
                    year,
                    seq,
                    pattern,
                    seq_padding: padding,
                    ..Default::default()
                },
            };
        }
        seq += 1;
    }
}

/// Why a series can't keep `pattern` for good: it would give a number twice.
fn pattern_problem(
    pattern: &str,
    rendered: &crate::placeholders::Rendered,
    yearly: bool,
    per_client: bool,
) -> Option<String> {
    let bare: String = pattern.chars().filter(|c| !c.is_whitespace()).collect();
    let has = |name: &str| bare.contains(&format!("{{{{{name}"));
    if let Some(w) = rendered.warnings.first() {
        return Some(format!(
            "{{{{{}}}}} isn't something a number can hold. Use {{{{prefix}}}}, {{{{seq}}}}, {{{{year}}}} or {{{{yy}}}}.",
            w.placeholder
        ));
    }
    if !has("seq") {
        return Some("The pattern needs {{seq}}, the counting number, or every invoice gets the same number.".into());
    }
    if yearly && !has("year") && !has("yy") {
        return Some(
            "Numbers start again each year, so the pattern needs {{year}} or {{yy}}.".into(),
        );
    }
    if per_client && !has("prefix") {
        return Some(
            "Each client has a series of their own, so the pattern needs {{prefix}}.".into(),
        );
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn render(
    settings: &VaultSettings,
    identity: (&str, &Identity),
    client: Option<(&str, &Client)>,
    prefix: &str,
    seq: u32,
    pattern: &str,
    padding: Option<u32>,
    issue: NaiveDate,
) -> String {
    render_full(
        settings, identity, client, prefix, seq, pattern, padding, issue,
    )
    .text
}

#[allow(clippy::too_many_arguments)]
fn render_full(
    settings: &VaultSettings,
    identity: (&str, &Identity),
    client: Option<(&str, &Client)>,
    prefix: &str,
    seq: u32,
    pattern: &str,
    padding: Option<u32>,
    issue: NaiveDate,
) -> crate::placeholders::Rendered {
    let invoice = InvoiceFacts {
        seq: Some(u64::from(seq)),
        seq_padding: padding.unwrap_or(0),
        issue_date: Some(issue),
        prefix: Some(prefix.to_owned()).filter(|p| !p.is_empty()),
        ..Default::default()
    };
    Facts {
        settings,
        identity: Some(identity),
        client,
        invoice: Some(&invoice),
        period: None,
        vault_dir: None,
    }
    .context(Use::Text)
    .render(pattern)
}
