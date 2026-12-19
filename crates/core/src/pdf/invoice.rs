//! An invoice's PDF from the vault: which template, the data, the company's logo, and where the
//! file goes (decision 0024).

use std::path::{Component, Path, PathBuf};

use chrono::NaiveDate;

use super::data::{self, Source};
use super::{DEFAULT_TEMPLATE, Input};
use crate::invoices::{self, Loaded};
use crate::model::{Identity, Invoice};
use crate::placeholders::{Facts, InvoiceFacts, Use};
use crate::vault::{Result, Vault, VaultError, VaultPath};

/// Where PDFs go when nothing else says (`defaults.pdf_output` in vault.toml, client `[pdf].output`).
pub const DEFAULT_OUTPUT: &str =
    "{{vault}}/output/{{identity.slug}}/{{year}}/{{invoice.number_slug}}.pdf";

/// Where a quote's PDF goes (#7): beside the company's invoices, in a folder of their own.
pub const QUOTE_OUTPUT: &str =
    "{{vault}}/output/{{identity.slug}}/quotes/{{year}}/{{invoice.number_slug}}.pdf";

/// Everything one render needs.
pub struct Prepared {
    /// The template's name, for messages.
    pub name: String,
    pub template: String,
    pub data: serde_json::Value,
    pub files: Vec<(String, Vec<u8>)>,
    pub today: NaiveDate,
}

impl Prepared {
    pub fn input(&self) -> Input<'_> {
        Input {
            template: &self.template,
            data: &self.data,
            files: &self.files,
            today: self.today,
        }
    }
}

fn invalid(path: &str, message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: path.to_owned(),
        message: message.into(),
    }
}

/// The invoice's template name: its own, the client's, the vault's, then `default`.
pub fn template_name(inv: &Invoice, loaded: &Loaded) -> String {
    let client = loaded.client.as_ref().and_then(|(_, c)| c.pdf.as_ref());
    [
        inv.template.as_deref(),
        client.and_then(|p| p.template.as_deref()),
        loaded
            .settings
            .defaults
            .as_ref()
            .and_then(|d| d.pdf_template.as_deref()),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .find(|t| !t.is_empty())
    .unwrap_or("default")
    .to_owned()
}

/// `simple` or `detailed`: the invoice's, else the client's, else simple.
pub fn mode(inv: &Invoice, loaded: &Loaded) -> String {
    let client = loaded.client.as_ref().and_then(|(_, c)| c.pdf.as_ref());
    match inv
        .mode
        .as_deref()
        .or(client.and_then(|p| p.mode.as_deref()))
    {
        Some("detailed") => "detailed".into(),
        _ => "simple".into(),
    }
}

/// The language and formats `inv` prints in: those it was sent in, else the client's, else the
/// vault's (#10).
pub fn style(inv: &Invoice, loaded: &Loaded) -> crate::language::Style {
    crate::language::Style::of(
        &loaded.settings,
        loaded.client.as_ref().map(|(_, c)| c),
        inv.snapshot.as_ref(),
        "YYYY-MM-DD",
    )
}

/// The vault's `templates/pdf/<name>.typ`, else the app's own `default`.
fn template_source(vault: &Vault, name: &str) -> Result<String> {
    let path = VaultPath::new(&format!("templates/pdf/{name}.typ"))?;
    match vault.store().read(&path)? {
        Some(text) => Ok(text),
        None if name == "default" => Ok(DEFAULT_TEMPLATE.to_owned()),
        None => Err(invalid(
            path.as_str(),
            format!("There is no template \"{name}\" in templates/pdf."),
        )),
    }
}

/// What rendering `inv` (as saved, or as being edited) needs.
pub fn prepare(vault: &Vault, inv: &Invoice, today: NaiveDate) -> Result<Prepared> {
    let computed = invoices::preview(vault, inv, today)?;
    let loaded = Loaded::read(vault, inv)?;
    if computed.paper.parse::<typst::layout::Paper>().is_err() {
        let path = loaded
            .identity
            .as_ref()
            .and_then(|(slug, _)| Identity::path(slug).ok())
            .map(|p| p.to_string())
            .unwrap_or_default();
        return Err(invalid(
            &path,
            format!(
                "\"{}\" isn't a paper size Duly knows. Use \"a4\" or \"us-letter\".",
                computed.paper
            ),
        ));
    }
    let name = template_name(inv, &loaded);
    let template = template_source(vault, &name)?;

    // The logo, if the company has one that can be read; a missing file doesn't stop the PDF.
    let mut files = Vec::new();
    let mut logo = None;
    if let Some((slug, identity)) = &loaded.identity
        && let Some(file) = identity.logo.as_deref().filter(|f| !f.trim().is_empty())
        && let Ok(path) = VaultPath::new(&format!("identities/{slug}/{file}"))
        && let Ok(Some(bytes)) = vault.store().read_bytes(&path)
        && is_image(&bytes)
    {
        let name = format!("/logo-{}", file.replace('/', "-"));
        files.push((name.clone(), bytes));
        logo = Some(name);
    }

    let style = style(inv, &loaded);
    let words = super::labels::words(vault, &style.language)?;
    let data = data::build(&Source {
        invoice: inv,
        computed: &computed,
        style: &style,
        labels: &words.invoice,
        mode: &mode(inv, &loaded),
        logo: logo.as_deref(),
    });
    Ok(Prepared {
        name,
        template,
        data: serde_json::to_value(data).map_err(|e| invalid("", e.to_string()))?,
        files,
        today,
    })
}

/// PNG, JPEG, GIF, WebP or SVG by its first bytes: anything else isn't offered to the template.
fn is_image(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]);
    let text = text.trim_start_matches('\u{feff}').trim_start();
    bytes.starts_with(b"\x89PNG")
        || bytes.starts_with(b"\xff\xd8\xff")
        || bytes.starts_with(b"GIF8")
        || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"))
        || text.starts_with("<?xml")
        || text.starts_with("<svg")
}

/// Renders with `f`; if that fails while a logo is in, once more without it, so a logo that
/// can't be read never stops the PDF. A template's own mistake still shows.
fn render<T>(
    p: &mut Prepared,
    f: impl Fn(&Input) -> std::result::Result<T, super::PdfError>,
) -> Result<T> {
    let e = match f(&p.input()) {
        Ok(out) => return Ok(out),
        Err(e) => e,
    };
    if !p.files.is_empty() {
        p.files.clear();
        p.data["logo"] = serde_json::Value::Null;
        if let Ok(out) = f(&p.input()) {
            return Ok(out);
        }
    }
    Err(invalid(
        &format!("templates/pdf/{}.typ", p.name),
        format!("The PDF template has a mistake: {e}"),
    ))
}

/// The PDF file of `inv`.
pub fn pdf(vault: &Vault, inv: &Invoice, today: NaiveDate) -> Result<Vec<u8>> {
    render(&mut prepare(vault, inv, today)?, super::render_pdf)
}

/// How sharp the page images are, in pixels per point: the PDF fills the pane on a retina screen
/// (about 900 points wide, so some 1,800 pixels), and an A4 page at 3 is 1,786 pixels wide.
pub const PAGE_SCALE: f32 = 3.0;

/// The pages of `inv` as PNG images.
pub fn pages(vault: &Vault, inv: &Invoice, today: NaiveDate) -> Result<Vec<Vec<u8>>> {
    render(&mut prepare(vault, inv, today)?, |input| {
        super::render_pages(input, PAGE_SCALE)
    })
}

/// The file name an exported PDF gets: the number's, or for a draft `draft-<client>.pdf`.
pub fn file_name(inv: &Invoice, client_name: Option<&str>) -> String {
    match inv.number.as_deref().filter(|_| !inv.is_draft()) {
        Some(number) => format!("{}.pdf", crate::records::word(number, '-', "invoice")),
        None => format!(
            "draft-{}.pdf",
            crate::records::word(client_name.unwrap_or("invoice"), '-', "invoice")
        ),
    }
}

/// Where a numbered invoice's PDF is saved: the client's pattern, else the vault's, else
/// [`DEFAULT_OUTPUT`]. Relative patterns are inside the vault; nothing climbs out of its folder.
pub fn output_path(vault: &Vault, vault_dir: &Path, inv: &Invoice) -> Result<PathBuf> {
    let loaded = Loaded::read(vault, inv)?;
    let pattern = if inv.is_quote() {
        QUOTE_OUTPUT.to_owned()
    } else {
        invoice_output(&loaded)
    };
    let numbering = inv.numbering.as_ref();
    let facts = InvoiceFacts {
        number: inv.number.clone(),
        seq: numbering.map(|n| u64::from(n.seq)),
        seq_padding: numbering.and_then(|n| n.seq_padding).unwrap_or(0),
        issue_date: inv.issue_date.as_deref().and_then(invoices::compute::date),
        due_date: inv.due_date.as_deref().and_then(invoices::compute::date),
        total: inv
            .totals
            .as_ref()
            .zip(inv.currency.clone())
            .map(|(t, c)| (t.total, c)),
        prefix: numbering.map(|n| n.prefix.clone()),
        custom: Vec::new(),
        owed: None,
        snapshot: inv.snapshot.clone(),
    };
    let rendered = Facts {
        settings: &loaded.settings,
        identity: loaded.identity.as_ref().map(|(s, i)| (s.as_str(), i)),
        client: loaded.client.as_ref().map(|(s, c)| (s.as_str(), c)),
        invoice: Some(&facts),
        period: None,
        vault_dir: Some(vault_dir),
    }
    .context(Use::FilePath)
    .render(&pattern)
    .text;
    let path = Path::new(&rendered);
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        vault_dir.join(path)
    };
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(invalid(
            "vault.toml",
            format!("The PDF path \"{pattern}\" climbs out of its folder with \"..\"."),
        ));
    }
    if path
        .extension()
        .is_none_or(|e| !e.eq_ignore_ascii_case("pdf"))
    {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(".pdf");
        return Ok(path.with_file_name(name));
    }
    Ok(path)
}

/// The invoice PDF pattern: the client's, else the vault's, else [`DEFAULT_OUTPUT`].
fn invoice_output(loaded: &Loaded) -> String {
    loaded
        .client
        .as_ref()
        .and_then(|(_, c)| c.pdf.as_ref())
        .and_then(|p| p.output.as_deref())
        .or(loaded
            .settings
            .defaults
            .as_ref()
            .and_then(|d| d.pdf_output.as_deref()))
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .unwrap_or(DEFAULT_OUTPUT)
        .to_owned()
}

/// Writes `bytes` to `path` atomically, making its folder. Refuses to replace a file unless
/// `replace` is set.
pub fn write(path: &Path, bytes: &[u8], replace: bool) -> Result<bool> {
    let io = |e: std::io::Error| VaultError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    if path.exists() && !replace {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io)?;
    }
    crate::vault::atomic_write(path, bytes).map_err(io)?;
    Ok(true)
}

/// Saves a numbered invoice's PDF at its output path as it is sent. A file there named with this
/// invoice's number is its own (left by a send that didn't finish) and is replaced; any other file
/// (another invoice's, with a pattern that doesn't hold the number) is kept and this one gets " (2)".
/// Returns where it went: inside the vault relative to it, else the full path.
pub fn save_on_send(
    vault: &Vault,
    vault_dir: &Path,
    inv: &Invoice,
    today: NaiveDate,
) -> Result<String> {
    let bytes = pdf(vault, inv, today)?;
    let wanted = output_path(vault, vault_dir, inv)?;
    let stem = wanted
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let own = inv.number.as_deref().is_some_and(|n| {
        stem.to_lowercase()
            .contains(&crate::records::word(n, '-', ""))
    });
    let mut path = wanted.clone();
    let mut n = 2;
    while !write(&path, &bytes, own && path == wanted)? {
        path = wanted.with_file_name(format!("{stem} ({n}).pdf"));
        n += 1;
    }
    Ok(match path.strip_prefix(vault_dir) {
        Ok(inside) => inside.to_string_lossy().replace('\\', "/"),
        Err(_) => path.display().to_string(),
    })
}

/// What exporting did.
#[derive(Debug, Clone, PartialEq, serde::Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Exported {
    Saved {
        file: String,
    },
    /// A file of that name is there; nothing was written. Export again with `replace` to replace it.
    Exists {
        file: String,
    },
}

/// Writes the PDF of the invoice at `path` into `folder` under [`file_name`] (decision 0023: any
/// invoice; a draft's says so across the page; a sent one's is the file saved when it was sent).
pub fn export(
    vault: &Vault,
    vault_dir: &Path,
    path: &str,
    folder: &Path,
    replace: bool,
    today: NaiveDate,
) -> Result<Exported> {
    let file = invoices::load(vault, path, today)?;
    let target = folder.join(file_name(&file.invoice, Some(&file.computed.to.name)));
    let shown = target.display().to_string();
    // A sent invoice's copy (paid or not) is the file that was sent, when it's still there.
    let sent_file = (!matches!(file.invoice.state(), "draft" | "issued"))
        .then(|| saved_at(&file.invoice))
        .flatten()
        .and_then(|at| std::fs::read(vault_dir.join(at)).ok());
    let bytes = match sent_file {
        Some(bytes) => bytes,
        None => pdf(vault, &file.invoice, today)?,
    };
    Ok(if write(&target, &bytes, replace)? {
        Exported::Saved { file: shown }
    } else {
        Exported::Exists { file: shown }
    })
}

/// Where a sent invoice's PDF was saved, as its history records it.
pub fn saved_at(inv: &Invoice) -> Option<&str> {
    inv.history
        .iter()
        .rev()
        .find(|h| h.event == "pdf_saved")
        .and_then(|h| h.detail.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_files_are_named_by_number_or_as_a_draft() {
        let sent = Invoice {
            number: Some("AS-38/2026".into()),
            status: "sent".into(),
            ..Default::default()
        };
        assert_eq!(file_name(&sent, None), "as-38-2026.pdf");
        let draft = Invoice {
            status: "draft".into(),
            ..Default::default()
        };
        assert_eq!(
            file_name(&draft, Some("Example Technologies")),
            "draft-example-technologies.pdf"
        );
    }
}
