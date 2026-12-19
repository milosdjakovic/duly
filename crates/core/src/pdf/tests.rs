use std::fs;
use std::path::Path;

use super::data::{self, Source};
use super::*;
use crate::model::{Client, VaultSettings};
use crate::vault::Vault;

pub(crate) use crate::testing::{day, sample};

pub(crate) const NOW: &str = "2026-12-08T10:00:00+01:00";

/// A draft for Example Technologies with a week of work and a piece of work, saved.
pub(crate) fn draft(vault: &Vault) -> crate::invoices::InvoiceFile {
    use crate::model::{Line, Period};
    let file =
        crate::invoices::new_draft(vault, Some("example-tech"), NOW, day("2026-12-08")).unwrap();
    let mut inv = file.invoice.clone();
    inv.lines = vec![
        Line {
            description: "Software Development Services (30/11/2026 - 04/12/2026)".into(),
            quantity: Some(5.0),
            unit: Some("day".into()),
            rate: Some(50000),
            period: Some(Period {
                start: "2026-11-30".into(),
                end: "2026-12-04".into(),
                ..Default::default()
            }),
            ..Default::default()
        },
        Line {
            description: "Website redesign".into(),
            amount: 120000,
            ..Default::default()
        },
    ];
    match crate::invoices::save(
        vault,
        &file.path,
        inv,
        &file.revision,
        NOW,
        day("2026-12-08"),
    )
    .unwrap()
    {
        crate::invoices::InvoiceSave::Saved { file } => *file,
        other => panic!("{other:?}"),
    }
}

/// `file`'s data in `mode`.
fn data_of(vault: &Vault, file: &crate::invoices::InvoiceFile, mode: &str) -> serde_json::Value {
    let settings = vault
        .load::<VaultSettings>(&VaultSettings::path())
        .unwrap()
        .unwrap_or_default();
    let client = vault
        .load::<Client>(&Client::path("example-tech").unwrap())
        .unwrap();
    let style = crate::language::Style::of(
        &settings,
        client.as_ref(),
        file.invoice.snapshot.as_ref(),
        "YYYY-MM-DD",
    );
    let words = super::labels::words(vault, &style.language).unwrap();
    serde_json::to_value(data::build(&Source {
        invoice: &file.invoice,
        computed: &file.computed,
        style: &style,
        labels: &words.invoice,
        mode,
        logo: None,
    }))
    .unwrap()
}

fn input<'a>(data: &'a serde_json::Value) -> Input<'a> {
    Input {
        template: DEFAULT_TEMPLATE,
        data,
        files: &[],
        today: day("2026-12-08"),
    }
}

/// With `DULY_PDF_OUT` set, writes the PDF and its pages there to be looked at.
fn keep(name: &str, data: &serde_json::Value) {
    let Ok(dir) = std::env::var("DULY_PDF_OUT") else {
        return;
    };
    let dir = Path::new(&dir);
    fs::create_dir_all(dir).unwrap();
    fs::write(
        dir.join(format!("{name}.pdf")),
        render_pdf(&input(data)).unwrap(),
    )
    .unwrap(); // allow-direct-write
    for (i, png) in render_pages(&input(data), 2.0).unwrap().iter().enumerate() {
        fs::write(dir.join(format!("{name}-{}.png", i + 1)), png).unwrap(); // allow-direct-write
    }
}

// scenario: PDF-01
#[test]
fn an_invoice_prints_what_the_editor_shows() {
    let (_dir, vault) = sample();
    let file = draft(&vault);
    let data = data_of(&vault, &file, "simple");
    keep("simple", &data);
    let pages = page_texts(&input(&data)).unwrap();
    assert_eq!(pages.len(), 1);
    let text = &pages[0];
    for expected in [
        "INVOICE",
        "ACME STUDIO DOO",
        "EXAMPLE TECHNOLOGIES LTD",
        "Website redesign 1,200.00",
        "TOTAL 3,700.00 EUR",
        "XX00 0000 0000 0000 0000 00",
        "VAT not charged",
    ] {
        assert!(text.contains(expected), "no {expected:?} in\n{text}");
    }
    assert_eq!(file.computed.totals.total, 370000, "the editor's total");
}

// scenario: PDF-02
#[test]
fn a_drafts_pdf_shows_the_number_it_would_get_and_says_draft() {
    let (_dir, vault) = sample();
    let file = draft(&vault);
    let data = data_of(&vault, &file, "simple");
    let text = &page_texts(&input(&data)).unwrap()[0];
    assert_eq!(file.computed.number.as_deref(), Some("AS-38/2026"));
    assert!(text.contains("Invoice no. AS-38/2026"), "{text}");
    assert!(text.contains("DRAFT"), "{text}");
}

// scenario: PDF-03
#[test]
fn detailed_shows_quantity_rate_and_tax_and_a_long_invoice_repeats_the_header() {
    let (_dir, vault) = sample();
    let file = draft(&vault);
    let mut data = data_of(&vault, &file, "detailed");
    keep("detailed", &data);
    let text = &page_texts(&input(&data)).unwrap()[0];
    assert!(
        text.contains("DESCRIPTION QTY UNIT RATE TAX AMOUNT (EUR)"),
        "{text}"
    );
    assert!(text.contains("5 day 500.00 0% 2,500.00"), "{text}");
    assert!(text.contains("No VAT (O) on 3,700.00 0.00"), "{text}");

    let line = data["lines"][1].clone();
    data["lines"] = serde_json::Value::Array(vec![line; 60]);
    keep("long", &data);
    let pages = page_texts(&input(&data)).unwrap();
    assert!(pages.len() > 1, "one page");
    assert!(
        pages[1].contains("DESCRIPTION QTY UNIT RATE TAX AMOUNT (EUR)"),
        "{}",
        pages[1]
    );
}

/// Sends `file` as the app does: numbers it, saves its PDF, marks it sent.
pub(crate) fn send(
    vault: &Vault,
    dir: &Path,
    file: &crate::invoices::InvoiceFile,
) -> crate::invoices::IssueResult {
    crate::invoices::send(
        vault,
        &file.path,
        &file.revision,
        None,
        NOW,
        day("2026-12-08"),
        &|inv| super::invoice::save_on_send(vault, dir, inv, day("2026-12-08")).map(Some),
    )
    .unwrap()
}

fn sent(
    vault: &Vault,
    dir: &Path,
    file: &crate::invoices::InvoiceFile,
) -> crate::invoices::InvoiceFile {
    match send(vault, dir, file) {
        crate::invoices::IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn text_of(vault: &Vault, inv: &crate::model::Invoice) -> String {
    let p = super::invoice::prepare(vault, inv, day("2026-12-08")).unwrap();
    page_texts(&p.input()).unwrap().join("\n")
}

// scenario: PDF-04
#[test]
fn my_own_template_wins_and_its_mistake_is_shown() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    let own = dir.path().join("templates/pdf/default.typ");
    fs::create_dir_all(own.parent().unwrap()).unwrap();
    fs::write(
        &own,
        "#set text(font: \"Inter\")\nMine: #json(\"/data.json\").total",
    )
    .unwrap(); // allow-direct-write
    assert_eq!(text_of(&vault, &file.invoice), "Mine: 3,700.00");

    fs::write(&own, "Mine: #json(\"/data.json\").nope").unwrap(); // allow-direct-write
    let err = super::invoice::pdf(&vault, &file.invoice, day("2026-12-08")).unwrap_err();
    assert!(
        err.to_string()
            .contains("The PDF template has a mistake: line 1"),
        "{err}"
    );
}

// scenario: PDF-05
#[test]
fn sending_saves_the_pdf_where_invoices_go_and_a_failure_can_be_sent_again() {
    let (dir, vault) = sample();
    let done = sent(&vault, dir.path(), &draft(&vault));
    let saved = dir.path().join("output/acme-studio/2026/as-38-2026.pdf");
    assert!(fs::read(&saved).unwrap().starts_with(b"%PDF-"));
    let note = done
        .invoice
        .history
        .iter()
        .find(|h| h.event == "pdf_saved")
        .unwrap();
    assert_eq!(
        note.detail.as_deref(),
        Some("output/acme-studio/2026/as-38-2026.pdf")
    );

    // A file where the year's folder should be: the PDF can't be saved.
    fs::remove_dir_all(dir.path().join("output/acme-studio/2026")).unwrap();
    fs::write(dir.path().join("output/acme-studio/2026"), "").unwrap(); // allow-direct-write
    let crate::invoices::IssueResult::NotSent {
        file: kept,
        message,
    } = send(&vault, dir.path(), &draft(&vault))
    else {
        panic!("not reported as not sent");
    };
    assert!(!message.is_empty());
    assert_eq!(kept.path, "invoices/acme-studio/2026/as-39-2026.toml");
    assert_eq!(kept.invoice.status, "issued", "numbered, not sent");

    // Fixed, Send again with what the editor holds now: sent, one PDF.
    fs::remove_file(dir.path().join("output/acme-studio/2026")).unwrap();
    let again = sent(&vault, dir.path(), &kept);
    assert_eq!(again.invoice.status, "sent");
    let pdfs: Vec<_> = fs::read_dir(dir.path().join("output/acme-studio/2026"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(pdfs, ["as-39-2026.pdf"]);
}

// A PDF written before marking sent failed stays the invoice's own: a retry replaces it, never
// leaving "as-39-2026 (2).pdf" beside it; another invoice's file is kept.
#[test]
fn a_retry_replaces_its_own_pdf_and_keeps_anothers() {
    let (dir, vault) = sample();
    let first = draft(&vault);
    let folder = dir.path().join("output/acme-studio/2026");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("as-38-2026.pdf"), "left from a failed send").unwrap(); // allow-direct-write
    sent(&vault, dir.path(), &first);
    assert!(
        fs::read(folder.join("as-38-2026.pdf"))
            .unwrap()
            .starts_with(b"%PDF-")
    );
    assert!(!folder.join("as-38-2026 (2).pdf").exists());

    // A pattern without the number: the next invoice must not replace the first's file.
    let client = dir.path().join("clients/example-tech.toml");
    let text = fs::read_to_string(&client).unwrap()
        + "\n[pdf]\noutput = \"{{vault}}/output/{{client.slug}}.pdf\"\n";
    fs::write(&client, text).unwrap(); // allow-direct-write
    fs::write(
        dir.path().join("output/example-tech.pdf"),
        "another invoice",
    )
    .unwrap(); // allow-direct-write
    sent(&vault, dir.path(), &draft(&vault));
    assert_eq!(
        fs::read_to_string(dir.path().join("output/example-tech.pdf")).unwrap(),
        "another invoice"
    );
    assert!(dir.path().join("output/example-tech (2).pdf").is_file());
}

// scenario: PDF-07
#[test]
fn a_sent_invoice_prints_the_address_it_was_sent_with() {
    let (dir, vault) = sample();
    let done = sent(&vault, dir.path(), &draft(&vault));
    let company = dir.path().join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&company)
        .unwrap()
        .replace("Example Street 1", "New Street 9");
    fs::write(&company, text).unwrap(); // allow-direct-write
    let printed = text_of(&vault, &done.invoice);
    assert!(printed.contains("Example Street 1"), "{printed}");
    assert!(!printed.contains("New Street 9"));

    // The client's invoices print detailed from now on: this one keeps the layout it was sent in.
    let client = dir.path().join("clients/example-tech.toml");
    let text = fs::read_to_string(&client).unwrap() + "\n[pdf]\nmode = \"detailed\"\n";
    fs::write(&client, text).unwrap(); // allow-direct-write
    let printed = text_of(&vault, &done.invoice);
    assert!(!printed.contains("Qty"), "{printed}");

    // Its export is the very file that was sent.
    let saved = fs::read(dir.path().join("output/acme-studio/2026/as-38-2026.pdf")).unwrap();
    let folder = tempfile::tempdir().unwrap();
    super::invoice::export(
        &vault,
        dir.path(),
        &done.path,
        folder.path(),
        false,
        day("2026-12-09"),
    )
    .unwrap();
    assert_eq!(
        fs::read(folder.path().join("as-38-2026.pdf")).unwrap(),
        saved
    );
}

// scenario: PDF-08
#[test]
fn a_path_cant_escape_its_folder() {
    let (dir, vault) = sample();
    let client = dir.path().join("clients/example-tech.toml");
    let text = fs::read_to_string(&client).unwrap().replace(
        "name = \"EXAMPLE TECHNOLOGIES LTD\"",
        "name = \"../../Evil\"",
    );
    fs::write(
        &client,
        text + "\n[pdf]\noutput = \"{{vault}}/output/{{client.name}}.pdf\"\n",
    )
    .unwrap(); // allow-direct-write
    let done = sent(&vault, dir.path(), &draft(&vault));
    let at = done
        .invoice
        .history
        .iter()
        .find(|h| h.event == "pdf_saved")
        .unwrap();
    assert_eq!(at.detail.as_deref(), Some("output/---..-Evil.pdf"));
    assert!(dir.path().join("output/---..-Evil.pdf").is_file());
}

// scenario: PDF-06
#[test]
fn export_writes_to_the_picked_folder_and_replaces_only_when_asked() {
    use super::invoice::{Exported, export};
    let (dir, vault) = sample();
    let done = sent(&vault, dir.path(), &draft(&vault));
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("as-38-2026.pdf").display().to_string();
    let first = export(
        &vault,
        dir.path(),
        &done.path,
        folder.path(),
        false,
        day("2026-12-08"),
    )
    .unwrap();
    assert_eq!(first, Exported::Saved { file: file.clone() });
    fs::write(&file, "mine").unwrap(); // allow-direct-write
    let again = export(
        &vault,
        dir.path(),
        &done.path,
        folder.path(),
        false,
        day("2026-12-08"),
    )
    .unwrap();
    assert_eq!(again, Exported::Exists { file: file.clone() });
    assert_eq!(fs::read_to_string(&file).unwrap(), "mine");
    export(
        &vault,
        dir.path(),
        &done.path,
        folder.path(),
        true,
        day("2026-12-08"),
    )
    .unwrap();
    assert!(fs::read(&file).unwrap().starts_with(b"%PDF-"));
}

// scenario: PDF-09
#[test]
fn a_drafts_export_says_draft_and_is_named_after_the_client() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    let folder = tempfile::tempdir().unwrap();
    let done = super::invoice::export(
        &vault,
        dir.path(),
        &file.path,
        folder.path(),
        false,
        day("2026-12-08"),
    )
    .unwrap();
    let name = folder.path().join("draft-example-technologies-ltd.pdf");
    assert_eq!(
        done,
        super::invoice::Exported::Saved {
            file: name.display().to_string()
        }
    );
    assert!(text_of(&vault, &file.invoice).contains("DRAFT"));
}

// scenario: INV-04
#[test]
fn a_block_placed_under_the_payment_details_prints_there() {
    let (_dir, vault) = sample();
    let text = text_of(&vault, &draft(&vault).invoice);
    let payment = text.find("PAYMENT").expect("a payment section");
    let code = text
        .find("Purpose code: 280")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(code > payment, "{text}");
}

// scenario: PDF-10
#[test]
fn a_logo_that_cant_be_read_doesnt_stop_the_pdf() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    let company = dir.path().join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&company).unwrap().replacen(
        "name = \"ACME STUDIO DOO\"",
        "name = \"ACME STUDIO DOO\"\nlogo = \"logo.png\"",
        1,
    );
    fs::write(&company, text).unwrap(); // allow-direct-write
    let logo = dir.path().join("identities/acme-studio/logo.png");
    let pdf = || super::invoice::pdf(&vault, &file.invoice, day("2026-12-08"));

    // Missing, not an image, or an image that doesn't decode: the PDF is made without it.
    assert!(pdf().unwrap().starts_with(b"%PDF-"));
    fs::write(&logo, "not an image").unwrap(); // allow-direct-write
    assert!(pdf().unwrap().starts_with(b"%PDF-"));
    fs::write(&logo, b"\x89PNG broken").unwrap(); // allow-direct-write
    assert!(pdf().unwrap().starts_with(b"%PDF-"));

    // A real one is printed.
    let data = serde_json::json!({});
    let png = render_pages(
        &Input {
            template: "#set page(width: 20pt, height: 10pt)\n#rect(fill: black)",
            data: &data,
            files: &[],
            today: day("2026-12-08"),
        },
        1.0,
    )
    .unwrap()
    .remove(0);
    fs::write(&logo, png).unwrap(); // allow-direct-write
    let p = super::invoice::prepare(&vault, &file.invoice, day("2026-12-08")).unwrap();
    assert_eq!(p.data["logo"], "/logo-logo.png");
    assert!(pdf().unwrap().starts_with(b"%PDF-"));
}

/// The data templates read is a contract with the user's own templates (`version` 1): fields are
/// added freely; renaming or removing one needs a decision and a new version. This pins it.
#[test]
fn the_template_data_keeps_its_shape() {
    let (_dir, vault) = sample();
    let data = data_of(&vault, &draft(&vault), "detailed");
    let expected: serde_json::Value =
        serde_json::from_str(include_str!("tests/data-v1.json")).unwrap();
    if data != expected {
        std::fs::write(
            std::env::temp_dir().join("duly-data-v1.json"),
            serde_json::to_string_pretty(&data).unwrap(),
        )
        .unwrap(); // allow-direct-write
        panic!(
            "the template data changed; new shape in {:?}",
            std::env::temp_dir().join("duly-data-v1.json")
        );
    }
}

// scenario: PAY-12
#[test]
fn a_credit_notes_pdf_says_what_it_is_and_what_it_corrects() {
    let (dir, vault) = sample();
    let file = sent(&vault, dir.path(), &draft(&vault));
    let note =
        crate::invoices::corrections::credit_note(&vault, &file.path, NOW, day("2026-12-08"))
            .unwrap();
    let data = data_of(&vault, &note, "simple");
    let text = &page_texts(&input(&data)).unwrap()[0];
    assert!(text.contains("CREDIT NOTE"), "{text}");
    assert!(!text.contains("INVOICE"), "{text}");
    assert!(text.contains("Credit note no. AS-39/2026"), "{text}");
    assert!(text.contains("Corrects invoice AS-38/2026"), "{text}");
    assert!(!text.contains("Due date"), "{text}");
    assert!(!text.contains("IBAN"), "nothing to pay on it: {text}");
}

// scenario: PAY-06
#[test]
fn a_paid_invoices_export_is_still_the_file_that_was_sent() {
    let (dir, vault) = sample();
    let done = sent(&vault, dir.path(), &draft(&vault));
    let pay = crate::invoices::payments::NewPayment {
        date: "2026-12-10".into(),
        amount: None,
        method: None,
        note: None,
        ..Default::default()
    };
    crate::invoices::payments::record(
        &vault,
        &done.path,
        &done.revision,
        pay,
        NOW,
        day("2026-12-10"),
    )
    .unwrap();
    // Marked, so a fresh render can't pass for it.
    let at = dir.path().join("output/acme-studio/2026/as-38-2026.pdf");
    let saved = [fs::read(&at).unwrap(), b"%the-sent-copy".to_vec()].concat();
    fs::write(&at, &saved).unwrap(); // allow-direct-write
    let folder = tempfile::tempdir().unwrap();
    super::invoice::export(
        &vault,
        dir.path(),
        &done.path,
        folder.path(),
        false,
        day("2026-12-10"),
    )
    .unwrap();
    assert_eq!(
        fs::read(folder.path().join("as-38-2026.pdf")).unwrap(),
        saved
    );
}

// scenario: PDF-11
#[test]
fn headings_line_up_and_read_alike_and_one_rule_sits_above_the_total() {
    let (_dir, vault) = sample();
    let file = draft(&vault);
    let data = data_of(&vault, &file, "simple");
    keep("simple", &data);
    let pages = page_layout(&input(&data)).unwrap();
    let (runs, rules) = &pages[0];
    let texts = || runs.iter().map(|r| r.text.as_str()).collect::<Vec<_>>();
    let find = |t: &str| {
        runs.iter()
            .find(|r| r.text == t)
            .unwrap_or_else(|| panic!("no {t:?} in {:?}", texts()))
    };
    // Every section's heading starts at the page's left edge, in the same style.
    let from = find("FROM");
    for h in [find("DESCRIPTION"), find("PAYMENT DETAILS")] {
        assert!(
            (h.x - from.x).abs() < 0.5,
            "{h:?} starts where {from:?} does"
        );
        assert!(
            (h.size - from.size).abs() < 0.01,
            "{h:?} is as big as {from:?}"
        );
    }
    // The payment details are as big as the lines, and say what to quote with the payment.
    let line = runs.iter().find(|r| r.text.starts_with("Website")).unwrap();
    let iban = find("XX00 0000 0000 0000 0000 00");
    assert!(
        (iban.size - line.size).abs() < 0.01,
        "{iban:?} reads like {line:?}"
    );
    let reference = find("Reference");
    assert!(
        runs.iter()
            .any(|r| r.text == "AS-38/2026" && (r.y - reference.y).abs() < 1.0),
        "the reference is the invoice number: {:?}",
        texts()
    );
    // One rule between the last line and the total, not two.
    let total = find("TOTAL");
    let between: Vec<_> = rules
        .iter()
        .filter(|(y, _, _)| *y > line.y && *y < total.y)
        .collect();
    assert_eq!(between.len(), 1, "{between:?}");
}

// scenario: PDF-12
#[test]
fn the_pages_are_sharp_enough_to_fill_the_pane() {
    let (_dir, vault) = sample();
    let file = draft(&vault);
    let pages = super::invoice::pages(&vault, &file.invoice, day("2026-12-08")).unwrap();
    // A PNG's width is the big-endian number at bytes 16..20.
    let width = u32::from_be_bytes(pages[0][16..20].try_into().unwrap());
    assert!(
        width >= 1_700,
        "an A4 page {width} pixels wide is soft at the pane's width"
    );
}

/// Sets the sample company's paper, as the company form saves it.
fn set_paper(dir: &Path, paper: &str) {
    let company = dir.join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&company).unwrap().replace(
        "name = \"ACME STUDIO DOO\"\n",
        &format!("name = \"ACME STUDIO DOO\"\npaper = \"{paper}\"\n"),
    );
    fs::write(&company, text).unwrap(); // allow-direct-write
}

const A4: (f64, f64) = (595.28, 841.89);
const LETTER: (f64, f64) = (612.0, 792.0);

/// Each page of `inv`'s PDF is `size`, in points, give or take a hundredth.
fn assert_paper(vault: &Vault, inv: &crate::model::Invoice, size: (f64, f64)) {
    let p = super::invoice::prepare(vault, inv, day("2026-12-08")).unwrap();
    for (w, h) in page_sizes(&p.input()).unwrap() {
        assert!(
            (w - size.0).abs() < 0.01 && (h - size.1).abs() < 0.01,
            "{w} × {h} pt, not {size:?}"
        );
    }
}

/// The width and height of a PNG, the big-endian numbers at bytes 16..24.
fn png_size(png: &[u8]) -> (u32, u32) {
    let n = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    (n(16), n(20))
}

// scenario: PDF-19
#[test]
fn the_pdf_is_on_the_companys_paper() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    // The text in reading order, without the draft's mark, which sits across the page's middle.
    let text = || {
        text_of(&vault, &file.invoice)
            .lines()
            .filter(|l| *l != "DRAFT")
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_paper(&vault, &file.invoice, A4);
    let on_a4 = text();

    set_paper(dir.path(), "us-letter");
    assert_paper(&vault, &file.invoice, LETTER);
    assert_eq!(text(), on_a4, "the layout moved");

    // The preview's pages and the exported file are Letter too.
    let today = day("2026-12-08");
    let (w, h) = png_size(&super::invoice::pages(&vault, &file.invoice, today).unwrap()[0]);
    let ratio = f64::from(w) / f64::from(h);
    assert!((ratio - LETTER.0 / LETTER.1).abs() < 0.005, "{w} × {h} px");
    let bytes = super::invoice::pdf(&vault, &file.invoice, today).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(pdf.contains("/MediaBox[0 0 612 792]"), "no Letter MediaBox");

    // A long invoice runs onto a second page, with its total and payment details whole.
    let p = super::invoice::prepare(&vault, &file.invoice, today).unwrap();
    let mut data = p.data.clone();
    let line = data["lines"][1].clone();
    data["lines"] = serde_json::Value::Array(vec![line; 60]);
    keep("long-letter", &data);
    let pages = page_texts(&input(&data)).unwrap();
    assert!(pages.len() > 1, "one page");
    let last = pages.last().unwrap();
    for t in ["TOTAL", "IBAN", "SWIFT"] {
        assert!(last.contains(t), "{t} isn't on the last page: {last}");
    }
    for (w, h) in page_sizes(&input(&data)).unwrap() {
        assert!((w - LETTER.0).abs() < 0.01 && (h - LETTER.1).abs() < 0.01);
    }
}

// scenario: PDF-20
#[test]
fn a_sent_invoice_keeps_its_paper() {
    let (dir, vault) = sample();
    let done = sent(&vault, dir.path(), &draft(&vault));
    let snapshot = done.invoice.snapshot.as_ref().unwrap();
    assert_eq!(snapshot.paper.as_deref(), Some("a4"));

    set_paper(dir.path(), "us-letter");
    assert_paper(&vault, &done.invoice, A4);
    assert_paper(&vault, &draft(&vault).invoice, LETTER);

    // An invoice sent before v5 has no paper in its snapshot: it was A4.
    let mut old = done.invoice.clone();
    if let Some(s) = old.snapshot.as_mut() {
        s.paper = None;
    }
    assert_paper(&vault, &old, A4);
}

#[test]
fn a_paper_duly_doesnt_know_is_named_in_the_message() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    set_paper(dir.path(), "napkin");
    let e = super::invoice::prepare(&vault, &file.invoice, day("2026-12-08"))
        .err()
        .unwrap()
        .to_string();
    assert!(e.contains("\"napkin\" isn't a paper size"), "{e}");
    assert!(e.contains("identities/acme-studio/identity.toml"), "{e}");
}
