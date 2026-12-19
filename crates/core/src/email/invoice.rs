//! The email an invoice is sent with: from a Markdown template with placeholders (decision 0025),
//! edited in the Send dialog, then built into HTML and text with the PDF attached.

use base64::Engine;
use chrono::NaiveDate;
use pulldown_cmark::{Event, Parser, html};
use serde::{Deserialize, Serialize};

use super::accounts;
use super::outgoing::{Outgoing, Part};
use super::secrets::{Secrets, key};
use crate::invoices::{self, Loaded};
use crate::model::{EmailAccount, Identity, Invoice};
use crate::placeholders::{Facts, InvoiceFacts, Use, Warning, WarningKind};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// The bundled template, used when the vault has no `templates/email/default.md`.
pub const DEFAULT_TEMPLATE: &str = include_str!("default.md");

/// The account an invoice email goes from, as the Send dialog shows it.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct AccountRef {
    pub id: String,
    pub name: String,
    pub email: String,
    pub bcc_self: bool,
    pub has_password: bool,
}

/// The email as the template fills it in; every part can be changed before sending.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct InvoiceEmail {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    /// Markdown.
    pub body: String,
    /// None: no account in Settings (the user prepares the email themselves).
    pub account: Option<AccountRef>,
    /// The template's name.
    pub template: String,
    /// Placeholders without a value, e.g. "invoice.due_date has no value".
    pub warnings: Vec<String>,
}

/// What the user sends, as edited.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct EmailMessage {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub body: String,
}

fn invalid(path: &str, message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message: message.into(),
    }
}

/// The template's name: the client's `[email]`, else the company's `[sending]`, else `default`.
pub fn template_name(loaded: &Loaded) -> String {
    let client = loaded.client.as_ref().and_then(|(_, c)| c.email.as_ref());
    let company = loaded
        .identity
        .as_ref()
        .and_then(|(_, i)| i.sending.as_ref());
    [client, company]
        .into_iter()
        .flatten()
        .filter_map(|c| c.template.as_deref())
        .map(str::trim)
        .find(|t| !t.is_empty())
        .unwrap_or("default")
        .to_owned()
}

/// `(subject, body)` of a template file: TOML front matter between `+++` lines, then Markdown.
pub fn parse_template(path: &str, text: &str) -> Result<(String, String)> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let Some(rest) = text.strip_prefix("+++\n") else {
        return Err(invalid(
            path,
            "The email template has a mistake: it starts with a +++ line, then a line like subject = \"Invoice {{invoice.number}}\", then +++.",
        ));
    };
    let Some(end) = rest.find("\n+++") else {
        return Err(invalid(
            path,
            "The email template has a mistake: the second +++ line is missing.",
        ));
    };
    #[derive(Deserialize)]
    struct Front {
        #[serde(default)]
        subject: String,
    }
    let front: Front = toml::from_str(&rest[..end]).map_err(|e| {
        invalid(
            path,
            format!("The email template has a mistake: {}", e.message()),
        )
    })?;
    let body = rest[end + 4..]
        .trim_start_matches(['\n'])
        .trim_end()
        .to_owned();
    Ok((front.subject, body))
}

pub(crate) fn template_source(vault: &Vault, name: &str) -> Result<(String, String)> {
    template_in(vault, name, "en")
}

/// The app's own email `name` in `language`: English, or Serbian (Latin).
fn built_in(name: &str, language: &str) -> Option<&'static str> {
    let serbian = crate::language::is_serbian(language);
    Some(match (name, serbian) {
        ("default", false) => DEFAULT_TEMPLATE,
        ("default", true) => include_str!("default.sr.md"),
        ("reminder-1", false) => include_str!("reminder-1.md"),
        ("reminder-1", true) => include_str!("reminder-1.sr.md"),
        ("reminder-2", false) => include_str!("reminder-2.md"),
        ("reminder-2", true) => include_str!("reminder-2.sr.md"),
        ("quote", false) => include_str!("quote.md"),
        ("quote", true) => include_str!("quote.sr.md"),
        _ => return None,
    })
}

/// The template `name` for a client in `language` (#10): the vault's `<name>.<language>.md`, then
/// its `<name>.md`, then the app's own in the language, else in English.
pub(crate) fn template_in(vault: &Vault, name: &str, language: &str) -> Result<(String, String)> {
    let english = ["en", ""].contains(&crate::language::code(language).as_str());
    if !english {
        for code in crate::language::file_codes(language) {
            let Ok(path) = VaultPath::new(&format!("templates/email/{name}.{code}.md")) else {
                continue;
            };
            if let Some(text) = vault.store().read(&path)? {
                return parse_template(path.as_str(), &text);
            }
        }
    }
    let path = VaultPath::new(&format!("templates/email/{name}.md"))?;
    match vault.store().read(&path)? {
        Some(text) => parse_template(path.as_str(), &text),
        None => match built_in(name, language) {
            Some(text) => parse_template(name, text),
            None => Err(invalid(
                path.as_str(),
                format!("There is no email template \"{name}\" in templates/email."),
            )),
        },
    }
}

/// The account: the client's `[email].account`, else the company's `[sending].account`, else the
/// first one. None when there are none; a named one that's gone is a mistake to fix.
pub fn account(loaded: &Loaded) -> Result<Option<EmailAccount>> {
    let all = &loaded.settings.email_accounts;
    let client = loaded.client.as_ref().and_then(|(_, c)| c.email.as_ref());
    let company = loaded
        .identity
        .as_ref()
        .and_then(|(_, i)| i.sending.as_ref());
    let named = [client, company]
        .into_iter()
        .flatten()
        .filter_map(|c| c.account.as_deref())
        .map(str::trim)
        .find(|a| !a.is_empty());
    match named {
        // Only meaningful once there are accounts: the documented example's "default" with none.
        Some(id) if !all.is_empty() => all
            .iter()
            .find(|a| a.id == id)
            .cloned()
            .map(Some)
            .ok_or_else(|| {
                super::fail(format!(
                    "The email account \"{id}\" this client or company names isn't in Settings, Email."
                ))
            }),
        _ => Ok(all.first().cloned()),
    }
}

fn company_name(identity: Option<&Identity>) -> Option<&str> {
    identity.map(|i| {
        i.display_name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .unwrap_or(&i.name)
    })
}

/// The email for `inv` (as saved, or as being edited), filled in from its template.
pub fn compose(
    vault: &Vault,
    secrets: &dyn Secrets,
    inv: &Invoice,
    today: NaiveDate,
) -> Result<InvoiceEmail> {
    compose_with(vault, secrets, inv, today, None)
}

/// `compose` from the template `template` (e.g. `reminder-1`), else the client's or company's.
pub fn compose_with(
    vault: &Vault,
    secrets: &dyn Secrets,
    inv: &Invoice,
    today: NaiveDate,
    template: Option<&str>,
) -> Result<InvoiceEmail> {
    let loaded = Loaded::read(vault, inv)?;
    // A quote has its own email: the client's and company's templates are for invoices.
    let name = match template {
        Some(t) => t.to_owned(),
        None if inv.is_quote() => "quote".to_owned(),
        None => template_name(&loaded),
    };
    let language = crate::pdf::invoice::style(inv, &loaded).language;
    let source = template_in(vault, &name, &language)?;
    compose_from(vault, secrets, inv, today, name, source)
}

/// `compose` from a template's `(subject, body)` as given (the Settings preview, F044).
pub fn compose_from(
    vault: &Vault,
    secrets: &dyn Secrets,
    inv: &Invoice,
    today: NaiveDate,
    name: String,
    (subject, body): (String, String),
) -> Result<InvoiceEmail> {
    let computed = invoices::preview(vault, inv, today)?;
    let loaded = Loaded::read(vault, inv)?;
    let owed = if inv.is_draft() {
        None
    } else {
        let credited = invoices::payments::credited(vault, inv)?;
        computed
            .currency
            .clone()
            .map(|c| (invoices::payments::owed(inv, credited), c))
    };
    let numbering = inv.numbering.as_ref();
    let facts = InvoiceFacts {
        number: inv.number.clone().or(computed.number.clone()),
        seq: numbering.map(|n| u64::from(n.seq)),
        seq_padding: numbering.and_then(|n| n.seq_padding).unwrap_or(0),
        issue_date: invoices::compute::date(&computed.issue_date),
        due_date: computed
            .due_date
            .as_deref()
            .and_then(invoices::compute::date),
        total: computed
            .currency
            .clone()
            .map(|c| (computed.totals.total, c)),
        prefix: numbering.map(|n| n.prefix.clone()),
        custom: Vec::new(),
        owed,
        snapshot: inv.snapshot.clone(),
    };
    let context = Facts {
        settings: &loaded.settings,
        identity: loaded.identity.as_ref().map(|(s, i)| (s.as_str(), i)),
        client: loaded.client.as_ref().map(|(s, c)| (s.as_str(), c)),
        invoice: Some(&facts),
        period: None,
        vault_dir: None,
    };
    let subject = context.context(Use::Text).render(&subject);
    let body = context.context(Use::Markdown).render(&body);
    let mut warnings: Vec<String> = Vec::new();
    for w in subject.warnings.iter().chain(&body.warnings) {
        let w = worded(w);
        if !warnings.contains(&w) {
            warnings.push(w);
        }
    }

    let contacts = loaded
        .client
        .as_ref()
        .and_then(|(_, c)| c.contacts.clone())
        .unwrap_or_default();
    let account = account(&loaded)?.map(|a| AccountRef {
        has_password: a.security == "none" || secrets.get(&key(&a)).ok().flatten().is_some(),
        id: a.id,
        name: a.name,
        email: a.email,
        bcc_self: a.bcc_self,
    });
    Ok(InvoiceEmail {
        to: contacts.to,
        cc: contacts.cc,
        bcc: contacts.bcc,
        subject: subject.text.replace(['\r', '\n'], " ").trim().to_owned(),
        body: body.text,
        account,
        template: name,
        warnings,
    })
}

/// A placeholder warning in words.
pub(crate) fn worded(w: &Warning) -> String {
    let p = &w.placeholder;
    match &w.kind {
        WarningKind::Missing => format!("{{{{{p}}}}} has no value for this invoice"),
        WarningKind::Unknown => format!("{{{{{p}}}}} isn't a placeholder"),
        WarningKind::UnknownFilter { filter } | WarningKind::BadFilter { filter } => {
            format!("{{{{{p}}}}} has a filter that doesn't work: {filter}")
        }
        WarningKind::Unclosed => format!("{{{{{p} is missing its }}}}"),
        WarningKind::OnlyInFilePaths => format!("{{{{{p}}}}} only works in file paths"),
        WarningKind::Language { language } => {
            format!("Dates in {{{{{p}}}}} are in English: no month names for \"{language}\" yet")
        }
    }
}

/// An image file of the company's for the email: PNG or JPEG only (mail apps don't show SVG).
fn image(vault: &Vault, slug: &str, file: Option<&str>) -> Option<(Vec<u8>, &'static str)> {
    let file = file.map(str::trim).filter(|f| !f.is_empty())?;
    let path = VaultPath::new(&format!("identities/{slug}/{file}")).ok()?;
    let bytes = vault.store().read_bytes(&path).ok()??;
    if bytes.starts_with(b"\x89PNG") {
        Some((bytes, "image/png"))
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some((bytes, "image/jpeg"))
    } else {
        None
    }
}

/// Markdown to HTML. Raw HTML in it is shown as text: values and templates never become markup.
fn markdown(body: &str) -> String {
    let events = Parser::new(body).map(|e| match e {
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// Where a company's signature puts its logo and its signature image.
const LOGO: &str = "{{logo}}";
const SIGNATURE_IMAGE: &str = "{{signature_image}}";

/// A signature's Markdown to HTML: as [`markdown`], with each line its own line.
fn signature_markdown(sig: &str) -> String {
    let events = Parser::new(sig).map(|e| match e {
        Event::Html(t) | Event::InlineHtml(t) => Event::Text(t),
        Event::SoftBreak => Event::HardBreak,
        other => other,
    });
    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// Markdown's `\\*` and the like back to `*`, for the plain-text part.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            // An escape: the next character is written as it is.
            Some(&n) if c == '\\' && n.is_ascii_punctuation() => {
                out.push(n);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The email's parts: HTML (images as `src`s given), its text, and the images to attach inline.
struct Built {
    html: String,
    text: String,
    images: Vec<Part>,
}

/// `src(name, bytes, type)` gives an image's `src`: `cid:` for the email, a data URL for the preview.
fn build(
    vault: &Vault,
    loaded: &Loaded,
    body: &str,
    src: &dyn Fn(&str, &[u8], &str) -> String,
) -> Built {
    let identity = loaded.identity.as_ref();
    let company = company_name(identity.map(|(_, i)| i)).unwrap_or_default();
    let mut images = Vec::new();
    let mut top = String::new();
    let mut bottom = String::new();
    // The text part reads as written: Markdown's escapes come out.
    let mut text = unescape(body.trim_end());
    if let Some((slug, i)) = identity {
        let sig = i
            .signature_text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or_default();
        let mut sig_html = if sig.is_empty() {
            String::new()
        } else {
            signature_markdown(sig)
        };
        // An image goes where the signature puts it ({{logo}}, {{signature_image}}), else the logo
        // at the top and the signature image under the text.
        let logo = image(vault, slug, i.logo.as_deref());
        if let Some((bytes, kind)) = logo {
            let tag = format!(
                "<img src=\"{}\" alt=\"{}\" style=\"max-height:48px;max-width:220px\">",
                src("logo", &bytes, kind),
                escape(company)
            );
            if sig_html.contains(LOGO) {
                sig_html = sig_html.replace(LOGO, &tag);
            } else {
                top = format!("<p style=\"margin:0 0 20px\">{tag}</p>");
            }
            images.push(Part {
                name: "logo".into(),
                content_type: kind.into(),
                bytes,
            });
        }
        let signature = image(vault, slug, i.signature.as_deref());
        let mut sig_after = String::new();
        if let Some((bytes, kind)) = signature {
            let tag = format!(
                "<img src=\"{}\" alt=\"\" style=\"max-height:80px;max-width:240px\">",
                src("signature", &bytes, kind)
            );
            if sig_html.contains(SIGNATURE_IMAGE) {
                sig_html = sig_html.replace(SIGNATURE_IMAGE, &tag);
            } else {
                sig_after = format!("<p>{tag}</p>");
            }
            images.push(Part {
                name: "signature".into(),
                content_type: kind.into(),
                bytes,
            });
        }
        // A token whose image isn't there leaves nothing behind.
        bottom += &sig_html
            .replace(&format!("{LOGO}<br />\n"), "")
            .replace(&format!("{SIGNATURE_IMAGE}<br />\n"), "")
            .replace(LOGO, "")
            .replace(SIGNATURE_IMAGE, "");
        bottom += &sig_after;
        let plain: Vec<&str> = sig
            .lines()
            .filter(|l| !matches!(l.trim(), LOGO | SIGNATURE_IMAGE))
            .collect();
        let plain = unescape(
            plain
                .join("\n")
                .replace(LOGO, "")
                .replace(SIGNATURE_IMAGE, "")
                .trim(),
        );
        if !plain.is_empty() {
            text += &format!("\n\n{plain}");
        }
    }
    let html = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"></head>\
         <body style=\"margin:0;padding:24px;background:#ffffff;color:#1a1a1a;font-family:-apple-system,'Segoe UI',Helvetica,Arial,sans-serif;font-size:15px;line-height:1.5\">\
         <div style=\"max-width:600px\">{top}{}{bottom}</div></body></html>",
        markdown(body)
    );
    Built {
        html,
        text: text + "\n",
        images,
    }
}

/// How the email will look, images included, for the Send dialog.
pub fn preview(vault: &Vault, inv: &Invoice, body: &str) -> Result<String> {
    let loaded = Loaded::read(vault, inv)?;
    let data = |_: &str, bytes: &[u8], kind: &str| {
        format!(
            "data:{kind};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        )
    };
    Ok(build(vault, &loaded, body, &data).html)
}

/// The email ready to send: `message` as edited, from `account`, with the PDFs attached.
pub fn outgoing(
    vault: &Vault,
    inv: &Invoice,
    account: &EmailAccount,
    message: &EmailMessage,
    pdfs: Vec<Part>,
) -> Result<Outgoing> {
    let loaded = Loaded::read(vault, inv)?;
    let cid = |name: &str, _: &[u8], _: &str| format!("cid:{name}");
    let built = build(vault, &loaded, &message.body, &cid);
    let company = company_name(loaded.identity.as_ref().map(|(_, i)| i));
    let mut bcc = message.bcc.clone();
    if account.bcc_self
        && !bcc
            .iter()
            .any(|b| b.trim().eq_ignore_ascii_case(&account.email))
    {
        bcc.push(account.email.clone());
    }
    Ok(Outgoing {
        from: accounts::from(account, company),
        to: message.to.clone(),
        cc: message.cc.clone(),
        bcc,
        subject: message.subject.clone(),
        text: built.text,
        html: Some(built.html),
        inline: built.images,
        attachments: pdfs,
    })
}
