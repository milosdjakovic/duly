//! The context for a render, built from the records an invoice draws on.

use std::path::Path;

use chrono::{Datelike, NaiveDate};

use super::{CATALOG, Context, Use, Value};
use crate::model::{Client, CustomField, Identity, VaultSettings};

/// What an invoice adds; F009 fills it from the invoice being made.
#[derive(Debug, Clone, Default)]
pub struct InvoiceFacts {
    pub number: Option<String>,
    pub seq: Option<u64>,
    /// Minimum digits of `{{seq}}` (the numbering's `seq_padding`).
    pub seq_padding: u32,
    pub issue_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    /// Minor units and currency.
    pub total: Option<(i64, String)>,
    /// Still owed once sent, after payments and credit notes: `{{owed}}` (F016).
    pub owed: Option<(i64, String)>,
    /// The series prefix the number came from; none = worked out from the client and company.
    pub prefix: Option<String>,
    pub custom: Vec<CustomField>,
}

/// The records behind one render. Leave out what doesn't exist yet: its placeholders are gaps.
#[derive(Debug, Clone, Copy)]
pub struct Facts<'a> {
    pub settings: &'a VaultSettings,
    pub identity: Option<(&'a str, &'a Identity)>,
    pub client: Option<(&'a str, &'a Client)>,
    pub invoice: Option<&'a InvoiceFacts>,
    /// First and last day.
    pub period: Option<(NaiveDate, NaiveDate)>,
    /// For `{{vault}}` in file paths.
    pub vault_dir: Option<&'a Path>,
}

impl Facts<'_> {
    pub fn context(&self, use_: Use) -> Context {
        let mut c = Context::new(use_);
        for (path, _) in CATALOG {
            c.known(path);
        }
        let client = self.client.map(|(_, c)| c);
        let pick = |own: Option<&Option<String>>, vault: &Option<String>| {
            own.and_then(|v| v.as_deref())
                .or(vault.as_deref())
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
        };
        let format = pick(client.map(|c| &c.date_format), &self.settings.date_format)
            .unwrap_or_else(|| "YYYY-MM-DD".to_owned());
        let language = pick(client.map(|c| &c.language), &self.settings.language)
            .unwrap_or_else(|| "en".to_owned());
        c.dates(&format, &language);

        let text = |c: &mut Context, path: &str, value: Option<&str>| {
            if let Some(v) = value.filter(|v| !v.trim().is_empty()) {
                c.set(path, Value::Text(v.to_owned()));
            }
        };
        if let Some((slug, identity)) = self.identity {
            text(&mut c, "identity.name", Some(&identity.name));
            text(&mut c, "identity.slug", Some(slug));
            let prefix = identity
                .numbering
                .as_ref()
                .and_then(|n| n.prefix.as_deref());
            text(&mut c, "identity.prefix", prefix);
            custom(&mut c, "identity", &identity.custom);
        }
        if let Some((slug, client)) = self.client {
            text(&mut c, "client.name", Some(&client.name));
            text(&mut c, "client.slug", Some(slug));
            custom(&mut c, "client", &client.custom);
        }
        let series = self
            .invoice
            .and_then(|i| i.prefix.clone())
            .or_else(|| self.prefix());
        text(&mut c, "prefix", series.as_deref());

        if let Some(inv) = self.invoice {
            if let Some(number) = inv.number.as_deref() {
                text(&mut c, "invoice.number", Some(number));
                let slug = crate::records::word(number, '-', "");
                text(&mut c, "invoice.number_slug", Some(&slug));
            }
            if let Some(seq) = inv.seq {
                let width = inv.seq_padding as usize;
                c.set("seq", Value::Text(format!("{seq:0width$}")));
            }
            if let Some(issued) = inv.issue_date {
                c.set("invoice.issue_date", Value::Date(issued));
                c.set("year", Value::Int(i64::from(issued.year())));
                c.set(
                    "yy",
                    Value::Text(format!("{:02}", issued.year().rem_euclid(100))),
                );
            }
            if let Some(due) = inv.due_date {
                c.set("invoice.due_date", Value::Date(due));
            }
            if let Some((minor, currency)) = &inv.total {
                c.set("total", Value::Money(*minor, currency.clone()));
            }
            if let Some((minor, currency)) = &inv.owed {
                c.set("outstanding", Value::Money(*minor, currency.clone()));
                // The earlier name, kept so templates written with it still work.
                c.set("owed", Value::Money(*minor, currency.clone()));
            }
            custom(&mut c, "invoice", &inv.custom);
        }
        if let Some((start, end)) = self.period {
            c.set("period.start", Value::Date(start));
            c.set("period.end", Value::Date(end));
            c.set("period.month", Value::Month(start));
            c.set(
                "period.week",
                Value::Int(i64::from(start.iso_week().week())),
            );
            c.set("period.year", Value::Int(i64::from(start.year())));
        }
        if let Some(dir) = self.vault_dir {
            c.set("vault", Value::Text(dir.to_string_lossy().into_owned()));
        }
        c
    }

    /// The prefix of the series a number comes from (decision 0022): the client's when the client
    /// or its company counts per client, else the company's.
    fn prefix(&self) -> Option<String> {
        let identity = self.identity.and_then(|(_, i)| i.numbering.as_ref());
        let client = self.client.and_then(|(_, c)| c.numbering.as_ref());
        let scope = client
            .and_then(|n| n.scope.as_deref())
            .or(identity.and_then(|n| n.scope.as_deref()))
            .unwrap_or("identity");
        let own = if scope == "client" { client } else { identity };
        own.and_then(|n| n.prefix.as_deref())
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
    }
}

/// A custom field's key: its own, or the one its label gives.
pub fn custom_key(field: &CustomField) -> String {
    match field
        .key
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
    {
        Some(k) => k.to_owned(),
        None => crate::records::word(&field.label, '_', "field"),
    }
}

/// `<owner>.custom.<key>` for each field, by its key or the key its label gives. A `date` field
/// whose value is an ISO date reads as a date.
fn custom(c: &mut Context, owner: &str, fields: &[CustomField]) {
    for field in fields {
        let path = format!("{owner}.custom.{}", custom_key(field));
        let date = (field.kind.as_deref() == Some("date"))
            .then(|| NaiveDate::parse_from_str(field.value.trim(), "%Y-%m-%d").ok())
            .flatten();
        match date {
            Some(d) => c.set(&path, Value::Date(d)),
            None if !field.value.trim().is_empty() => {
                c.set(&path, Value::Text(field.value.clone()))
            }
            None => {}
        }
    }
}
