//! The {{…}} engine for descriptions, emails, file names and numbers.
//! Syntax and placeholders: docs/vault-format/custom-fields.md.
//!
//! A render never fails: a missing value, an unknown placeholder or a bad filter leaves a gap (or the
//! value unfiltered) and adds a warning that screens show in their preview. Values are never parsed
//! again, so a client called "{{seq}}" stays that text.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use serde::Serialize;

/// What the rendered text is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Text,
    /// A file path: values can't add folders, and `{{vault}}` is allowed.
    FilePath,
    /// Markdown (an email's message): values are text, their `*`, `[`, `<` and the like escaped.
    Markdown,
}

/// A placeholder's value; dates, numbers and amounts keep their type until printed.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Int(i64),
    Date(NaiveDate),
    /// Minor units and an ISO 4217 code.
    Money(i64, String),
    /// A month, printed as its name and year in the context's language.
    Month(NaiveDate),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WarningKind {
    /// A known placeholder with no value here.
    Missing,
    /// Not a placeholder the app knows.
    Unknown,
    UnknownFilter {
        filter: String,
    },
    BadFilter {
        filter: String,
    },
    /// `{{` without `}}`; the text stays as written.
    Unclosed,
    /// `{{vault}}` outside a file path.
    OnlyInFilePaths,
    /// No month and day names for this language; English is used.
    Language {
        language: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Warning {
    pub placeholder: String,
    #[serde(flatten)]
    pub kind: WarningKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Rendered {
    pub text: String,
    pub warnings: Vec<Warning>,
}

/// The values one render can use, with the date format and language for dates.
#[derive(Debug, Clone)]
pub struct Context {
    use_: Use,
    values: BTreeMap<String, Value>,
    /// Placeholders that exist but have no value here (a gap, not a typo).
    known: BTreeSet<String>,
    date_format: String,
    language: String,
}

/// Every built-in placeholder with an example; the docs table (custom-fields.md) lists the same.
pub const CATALOG: &[(&str, &str)] = &[
    ("period.start", "07/09/2026"),
    ("period.end", "13/09/2026"),
    ("period.month", "September 2026"),
    ("period.week", "37"),
    ("period.year", "2026"),
    ("invoice.number", "EX-37/26"),
    ("invoice.number_slug", "ex-37-26"),
    ("seq", "37"),
    ("year", "2026"),
    ("yy", "26"),
    ("prefix", "EX"),
    ("invoice.issue_date", "11/09/2026"),
    ("invoice.due_date", "02/10/2026"),
    ("total", "300.00 EUR"),
    ("outstanding", "200.00 EUR"),
    ("client.name", "Example Ltd"),
    ("client.slug", "example-ltd"),
    ("identity.name", "Acme Studio"),
    ("identity.prefix", "AS"),
    ("identity.slug", "acme-studio"),
    ("vault", "/Users/me/Invoices"),
];

/// The widest `pad` filter; wider is a bad filter, not a huge string.
const MAX_PAD: usize = 32;

/// Prefixes of the user's own fields: any key under them is a placeholder, with or without a value.
const CUSTOM: [&str; 3] = ["client.custom.", "identity.custom.", "invoice.custom."];

impl Context {
    pub fn new(use_: Use) -> Self {
        Self {
            use_,
            values: BTreeMap::new(),
            known: BTreeSet::new(),
            date_format: "YYYY-MM-DD".to_owned(),
            language: "en".to_owned(),
        }
    }

    pub fn set(&mut self, path: &str, value: Value) {
        self.values.insert(path.to_owned(), value);
    }

    /// How dates print without a `date` filter, and the language of month and day names.
    pub fn dates(&mut self, format: &str, language: &str) {
        self.date_format = format.to_owned();
        self.language = language.to_owned();
    }

    /// A placeholder that is valid here even without a value.
    pub fn known(&mut self, path: &str) {
        self.known.insert(path.to_owned());
    }

    pub fn render(&self, text: &str) -> Rendered {
        let mut out = String::with_capacity(text.len());
        let mut warnings = Vec::new();
        let mut rest = text;
        while let Some(i) = rest.find("{{") {
            // `\{{` is a literal brace, except in file paths, where `\` separates folders.
            if self.use_ != Use::FilePath && rest[..i].ends_with('\\') {
                out.push_str(&rest[..i - 1]);
                out.push_str("{{");
                rest = &rest[i + 2..];
                continue;
            }
            out.push_str(&rest[..i]);
            let after = &rest[i + 2..];
            let Some(j) = closing(after) else {
                // Unclosed: the text stays as written, up to the next `{{`, which may be fine.
                let next = after.find("{{");
                let upto = next.map_or(after, |k| &after[..k]);
                let name = split_outside_quotes(upto, '|')
                    .first()
                    .map_or("", |s| s.trim());
                warnings.push(Warning {
                    placeholder: name.to_owned(),
                    kind: WarningKind::Unclosed,
                });
                if let Some(k) = next {
                    out.push_str(&rest[i..i + 2 + k]);
                    rest = &after[k..];
                    continue;
                }
                out.push_str(&rest[i..]);
                return Rendered {
                    text: out,
                    warnings,
                };
            };
            self.expand(&after[..j], &mut out, &mut warnings);
            rest = &after[j + 2..];
        }
        out.push_str(rest);
        Rendered {
            text: out,
            warnings,
        }
    }

    /// One `path | filter:"arg" | …`, appended to `out`.
    fn expand(&self, inner: &str, out: &mut String, warnings: &mut Vec<Warning>) {
        let parts = split_outside_quotes(inner, '|');
        let path = parts.first().map_or("", |p| p.trim());
        let warn = |warnings: &mut Vec<Warning>, kind| {
            warnings.push(Warning {
                placeholder: path.to_owned(),
                kind,
            })
        };
        if path == "vault" && self.use_ != Use::FilePath {
            warn(warnings, WarningKind::OnlyInFilePaths);
            return;
        }
        let mut value = self.values.get(path).cloned();
        let mut defaulted = false;
        for part in &parts[1..] {
            let (name, arg) = filter(part);
            let bad = |warnings: &mut Vec<Warning>| {
                warn(
                    warnings,
                    WarningKind::BadFilter {
                        filter: name.to_owned(),
                    },
                )
            };
            match name {
                "default" => {
                    let empty = match &value {
                        None => true,
                        Some(Value::Text(t)) => t.trim().is_empty(),
                        Some(_) => false,
                    };
                    if empty {
                        value = Some(Value::Text(arg.unwrap_or_default()));
                        defaulted = true;
                    }
                }
                "upper" | "lower" | "slug" | "pad" | "date" => {
                    let Some(v) = value.take() else { continue };
                    value = Some(match (name, v) {
                        ("pad", v) => match (arg.as_deref().map(str::parse::<usize>), v) {
                            (Some(Ok(w)), v) if w > MAX_PAD => {
                                bad(warnings);
                                v
                            }
                            (Some(Ok(w)), Value::Int(n)) => Value::Text(format!("{n:0w$}")),
                            (Some(Ok(w)), Value::Text(t))
                                if !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()) =>
                            {
                                Value::Text(format!("{t:0>w$}"))
                            }
                            (_, v) => {
                                bad(warnings);
                                v
                            }
                        },
                        ("date", v) => {
                            let day = match &v {
                                Value::Date(d) => Some(*d),
                                Value::Text(t) => {
                                    NaiveDate::parse_from_str(t.trim(), "%Y-%m-%d").ok()
                                }
                                _ => None,
                            };
                            match (day, arg) {
                                (Some(d), Some(format)) => {
                                    Value::Text(self.date(d, &format, path, warnings))
                                }
                                _ => {
                                    bad(warnings);
                                    v
                                }
                            }
                        }
                        (name, v) => {
                            let text = self.text(path, &v, warnings);
                            Value::Text(match name {
                                "upper" => text.to_uppercase(),
                                "lower" => text.to_lowercase(),
                                _ => crate::records::word(&text, '-', ""),
                            })
                        }
                    });
                }
                other => warn(
                    warnings,
                    WarningKind::UnknownFilter {
                        filter: other.to_owned(),
                    },
                ),
            }
        }
        let known = self.values.contains_key(path)
            || self.known.contains(path)
            || CUSTOM.iter().any(|p| path.starts_with(p));
        let Some(value) = value else {
            warn(
                warnings,
                if known {
                    WarningKind::Missing
                } else {
                    WarningKind::Unknown
                },
            );
            if self.use_ == Use::FilePath {
                // A gap must not make the path absolute or leave an empty folder name.
                out.push('-');
            }
            return;
        };
        if defaulted && !known {
            // The default fills the gap, but a misspelt name is still worth a warning.
            warn(warnings, WarningKind::Unknown);
        }
        let text = self.text(path, &value, warnings);
        if self.use_ == Use::FilePath && path != "vault" {
            let safe = file_safe(&text);
            out.push_str(if safe.trim().is_empty() { "-" } else { &safe });
        } else if self.use_ == Use::Markdown {
            out.push_str(&markdown_safe(&text));
        } else {
            out.push_str(&text);
        }
    }

    fn text(&self, path: &str, value: &Value, warnings: &mut Vec<Warning>) -> String {
        match value {
            Value::Text(t) => t.clone(),
            Value::Int(n) => n.to_string(),
            Value::Date(d) => self.date(*d, &self.date_format, path, warnings),
            Value::Money(minor, currency) => money(*minor, currency, &self.language),
            Value::Month(d) => self.date(*d, "MMMM YYYY", path, warnings),
        }
    }

    fn date(
        &self,
        day: NaiveDate,
        format: &str,
        path: &str,
        warnings: &mut Vec<Warning>,
    ) -> String {
        let (text, fallback) = dates::format(day, format, &self.language);
        if fallback {
            let kind = WarningKind::Language {
                language: self.language.clone(),
            };
            if !warnings
                .iter()
                .any(|w| w.placeholder == path && w.kind == kind)
            {
                warnings.push(Warning {
                    placeholder: path.to_owned(),
                    kind,
                });
            }
        }
        text
    }
}

/// Index of the `}}` that closes a placeholder, skipping any inside quoted arguments.
fn closing(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut quoted = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if quoted => i += 1,
            b'"' => quoted = !quoted,
            b'}' if !quoted && bytes.get(i + 1) == Some(&b'}') => return Some(i),
            // Another placeholder starts first: this one isn't closed.
            b'{' if !quoted && bytes.get(i + 1) == Some(&b'{') => return None,
            _ => {}
        }
        i += 1;
    }
    None
}

fn split_outside_quotes(text: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut quoted, mut escaped) = (0, false, false);
    for (i, c) in text.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            c if c == sep && !quoted => {
                parts.push(&text[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// `name` or `name:arg`, with a quoted argument unescaped.
fn filter(part: &str) -> (&str, Option<String>) {
    let part = part.trim();
    let Some((name, arg)) = part.split_once(':') else {
        return (part, None);
    };
    let arg = arg.trim();
    let arg = match arg.strip_prefix('"').and_then(|a| a.strip_suffix('"')) {
        Some(inner) => {
            let mut out = String::new();
            let mut chars = inner.chars();
            while let Some(c) = chars.next() {
                if c == '\\' {
                    if let Some(next) = chars.next() {
                        out.push(next);
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
        None => arg.to_owned(),
    };
    (name.trim(), Some(arg))
}

/// A value inside a file path: no folders of its own, no climbing up, no hidden files, and no
/// characters a file system refuses. Each such character becomes `-`.
fn file_safe(text: &str) -> String {
    let mut out: String = text
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    let dots = out.len() - out.trim_start_matches('.').len();
    out.replace_range(..dots, &"-".repeat(dots));
    out
}

/// "1,234.50 EUR"; Serbian groups with dots and uses a decimal comma.
fn money(minor: i64, currency: &str, language: &str) -> String {
    let digits = crate::money::minor_digits(currency) as usize;
    let (group, decimal) = if dates::is_serbian(language) {
        ('.', ',')
    } else {
        (',', '.')
    };
    let sign = if minor < 0 { "-" } else { "" };
    let abs = minor.unsigned_abs().to_string();
    let abs = format!("{abs:0>width$}", width = digits + 1);
    let (whole, fraction) = abs.split_at(abs.len() - digits);
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(group);
        }
        grouped.push(c);
    }
    if digits > 0 {
        format!("{sign}{grouped}{decimal}{fraction} {currency}")
    } else {
        format!("{sign}{grouped} {currency}")
    }
}

/// `text` as Markdown that shows it as written: punctuation Markdown acts on is escaped.
fn markdown_safe(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if "\\`*_[]<>#|~".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

pub mod available;
mod dates;
mod facts;

/// `day` written in `format` (e.g. "DD/MM/YYYY", "D MMMM YYYY") and `language`, as placeholders do.
pub fn format_date(day: chrono::NaiveDate, format: &str, language: &str) -> String {
    dates::format(day, format, language).0
}

#[allow(unused_imports)] // F009 uses them
pub use facts::{Facts, InvoiceFacts};

#[cfg(test)]
mod tests;
