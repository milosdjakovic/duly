//! Email templates in Settings (F044): the app's three and the vault's own in
//! `templates/email/<name>.md`, listed, saved, put back, deleted and previewed. Sending reads the
//! same files (decision 0025), so what is previewed here is what goes.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use toml_edit::DocumentMut;

use super::invoice::{self, parse_template, template_source, worded};
use super::secrets::Secrets;
use crate::model::{Client, Identity, Invoice};
use crate::placeholders::{CATALOG, Context, Use, Value};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// The app's own templates, in the order Settings lists them.
pub const BUILT_IN: [(&str, &str); 3] = [
    ("default", "Invoice email"),
    ("reminder-1", "First reminder"),
    ("reminder-2", "Later reminders"),
];

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct EmailTemplate {
    /// The file name without `.md`.
    pub name: String,
    /// What a built-in one is for; none for the vault's own.
    pub title: Option<String>,
    pub subject: String,
    pub body: String,
    pub built_in: bool,
    /// A file in the vault: for a built-in, it is changed from the app's.
    pub in_vault: bool,
    /// Why the file can't be read; subject and body are then empty.
    pub problem: Option<String>,
    /// Clients and companies that name it.
    pub used_by: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct TemplatePreview {
    pub subject: String,
    /// The email as HTML, images inline.
    pub html: String,
    pub warnings: Vec<String>,
    /// The invoice the values come from; none when they are examples.
    pub invoice: Option<String>,
}

/// A template as edited, for the preview.
#[derive(Debug, Clone, Deserialize, specta::Type)]
pub struct TemplateDraft {
    pub subject: String,
    pub body: String,
}

fn fail(message: impl Into<String>) -> VaultError {
    super::fail(message)
}

fn path(name: &str) -> Result<VaultPath> {
    let ok = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !ok {
        return Err(fail(
            "A template's name has lowercase letters, digits and dashes only.",
        ));
    }
    VaultPath::new(&format!("templates/email/{name}.md"))
}

fn built_in(name: &str) -> Option<&'static str> {
    BUILT_IN.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}

/// Who names each template: `(template, client or company name)`.
fn users(vault: &Vault) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for c in crate::identities::list(vault)? {
        let Ok(p) = Identity::path(&c.slug) else {
            continue;
        };
        if let Some(t) = vault
            .load::<Identity>(&p)
            .ok()
            .flatten()
            .and_then(|i| i.sending)
            .and_then(|s| s.template)
        {
            out.push((t.trim().to_owned(), c.name.clone()));
        }
    }
    for c in crate::clients::list(vault)? {
        let Ok(p) = Client::path(&c.slug) else {
            continue;
        };
        if let Some(t) = vault
            .load::<Client>(&p)
            .ok()
            .flatten()
            .and_then(|i| i.email)
            .and_then(|s| s.template)
        {
            out.push((t.trim().to_owned(), c.name.clone()));
        }
    }
    Ok(out)
}

/// The app's three, then the vault's own by name.
pub fn list(vault: &Vault) -> Result<Vec<EmailTemplate>> {
    let dir = VaultPath::new("templates/email")?;
    let mut own: Vec<String> = vault
        .store()
        .list(&dir)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| {
            let file = e.path.as_str().rsplit('/').next()?.to_owned();
            file.strip_suffix(".md").map(str::to_owned)
        })
        .filter(|n| built_in(n).is_none() && path(n).is_ok())
        .collect();
    own.sort();
    let users = users(vault)?;
    let names = BUILT_IN.iter().map(|(n, _)| (*n).to_owned()).chain(own);
    Ok(names
        .map(|name| {
            let in_vault = path(&name).is_ok_and(|p| vault.store().exists(&p));
            let (subject, body, problem) = match template_source(vault, &name) {
                Ok((s, b)) => (s, b, None),
                Err(e) => (String::new(), String::new(), Some(e.to_string())),
            };
            EmailTemplate {
                title: built_in(&name).map(str::to_owned),
                built_in: built_in(&name).is_some(),
                used_by: users
                    .iter()
                    .filter(|(t, _)| *t == name)
                    .map(|(_, who)| who.clone())
                    .collect(),
                name,
                subject,
                body,
                in_vault,
                problem,
            }
        })
        .collect())
}

/// Writes the template; the file's other front matter keys are kept.
pub fn save(vault: &Vault, name: &str, subject: &str, body: &str) -> Result<()> {
    let p = path(name)?;
    let mut front = DocumentMut::new();
    if let Some(text) = vault.store().read(&p)? {
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        if let Some(rest) = text.strip_prefix("+++\n")
            && let Some(end) = rest.find("\n+++")
            && let Ok(doc) = rest[..end].parse::<DocumentMut>()
        {
            front = doc;
        }
    }
    front["subject"] = toml_edit::value(subject.replace(['\r', '\n'], " "));
    let text = format!(
        "+++\n{}+++\n{}\n",
        front,
        body.replace("\r\n", "\n").trim_end()
    );
    parse_template(p.as_str(), &text)?;
    vault.store().write(&p, &text)
}

/// A new template by name, starting from the invoice email. Its name: the one given, as a slug.
pub fn create(vault: &Vault, name: &str) -> Result<String> {
    let slug = crate::records::word(name, '-', "template");
    let p = path(&slug)?;
    if built_in(&slug).is_some() || vault.store().exists(&p) {
        return Err(fail(format!("There is a template \"{slug}\" already.")));
    }
    let (subject, body) = template_source(vault, "default")?;
    save(vault, &slug, &subject, &body)?;
    Ok(slug)
}

/// A built-in one goes back to the app's; the vault's own is deleted, unless something names it.
pub fn remove(vault: &Vault, name: &str) -> Result<()> {
    let p = path(name)?;
    if built_in(name).is_none() {
        let who: Vec<String> = users(vault)?
            .into_iter()
            .filter(|(t, _)| t == name)
            .map(|(_, w)| w)
            .collect();
        if !who.is_empty() {
            return Err(fail(format!(
                "{} {} this template. Pick another one there first.",
                who.join(", "),
                if who.len() == 1 { "uses" } else { "use" }
            )));
        }
    }
    if vault.store().exists(&p) {
        vault.delete(&p)?;
    }
    Ok(())
}

/// The invoice a preview is filled in from: the one at `path`, else the latest that isn't a draft,
/// else the latest draft.
fn sample(vault: &Vault, path: Option<&str>) -> Result<Option<(String, Invoice)>> {
    if let Some(p) = path {
        let vp = VaultPath::new(p)?;
        return Ok(vault.load::<Invoice>(&vp)?.map(|i| (p.to_owned(), i)));
    }
    let mut all: Vec<(String, Invoice)> = crate::invoices::paths(vault)?
        .into_iter()
        .filter_map(|p| Some((p.to_string(), vault.load::<Invoice>(&p).ok()??)))
        .filter(|(_, i)| !i.is_credit_note())
        .collect();
    all.sort_by(|(_, a), (_, b)| {
        (!a.is_draft(), a.issue_date.clone()).cmp(&(!b.is_draft(), b.issue_date.clone()))
    });
    Ok(all.pop())
}

/// The template as edited, filled in from an invoice (`invoice`, else a recent one), or from the
/// placeholders' examples when the vault has none.
pub fn preview(
    vault: &Vault,
    secrets: &dyn Secrets,
    draft: &TemplateDraft,
    invoice: Option<&str>,
    today: NaiveDate,
) -> Result<TemplatePreview> {
    let source = (draft.subject.clone(), draft.body.clone());
    if let Some((_, inv)) = sample(vault, invoice)? {
        let email = invoice::compose_from(vault, secrets, &inv, today, String::new(), source)?;
        return Ok(TemplatePreview {
            html: invoice::preview(vault, &inv, &email.body)?,
            subject: email.subject,
            warnings: email.warnings,
            invoice: inv.number.clone().or(Some("a draft".to_owned())),
        });
    }
    let fill = |use_| {
        let mut c = Context::new(use_);
        for (key, example) in CATALOG {
            c.set(key, Value::Text((*example).to_owned()));
        }
        c
    };
    let subject = fill(Use::Text).render(&draft.subject);
    let body = fill(Use::Markdown).render(&draft.body);
    let mut warnings: Vec<String> = Vec::new();
    for w in subject.warnings.iter().chain(&body.warnings) {
        let w = worded(w);
        if !warnings.contains(&w) {
            warnings.push(w);
        }
    }
    Ok(TemplatePreview {
        html: invoice::preview(vault, &Invoice::default(), &body.text)?,
        subject: subject.text.replace(['\r', '\n'], " ").trim().to_owned(),
        warnings,
        invoice: None,
    })
}
