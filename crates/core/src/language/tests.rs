use std::fs;
use std::path::Path;

use super::*;
use crate::email::secrets::Memory;
use crate::invoices::{self, InvoiceFile, InvoiceSave, IssueResult};
use crate::pdf::tests::{NOW, day, draft, sample};

/// Example Tech's file with `keys` (top-level TOML) added.
fn client_says(dir: &Path, keys: &str) {
    let p = dir.join("clients/example-tech.toml");
    let text = fs::read_to_string(&p).unwrap().replacen(
        "blocks = [\"purpose-code\"]\n",
        &format!("blocks = [\"purpose-code\"]\n{keys}\n"),
        1,
    );
    fs::write(p, text).unwrap(); // allow-direct-write
}

pub(crate) fn write(dir: &Path, path: &str, text: &str) {
    let p = dir.join(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap(); // allow-direct-write
}

pub(crate) fn pdf_text(vault: &Vault, inv: &crate::model::Invoice) -> String {
    let p = crate::pdf::invoice::prepare(vault, inv, day("2026-12-08")).unwrap();
    crate::pdf::page_texts(&p.input()).unwrap().join("\n")
}

fn send(vault: &Vault, f: &InvoiceFile) -> InvoiceFile {
    match invoices::send(
        vault,
        &f.path,
        &f.revision,
        None,
        NOW,
        day("2026-12-08"),
        &|_| Ok(None),
    )
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

// scenario: LANG-01
#[test]
fn a_serbian_clients_pdf_is_in_serbian() {
    let (dir, vault) = sample();
    client_says(dir.path(), "language = \"sr\"");
    let text = pdf_text(&vault, &draft(&vault).invoice);
    for word in [
        "FAKTURA",
        "Broj fakture",
        "Datum izdavanja",
        "UKUPNO",
        "3.700,00",
    ] {
        assert!(text.contains(word), "{word} in {text}");
    }
    assert!(!text.contains("Date of issue"), "{text}");
    assert!(!text.contains("3,700.00"), "{text}");
}

// scenario: LANG-02
#[test]
fn a_number_format_of_the_clients_own() {
    let (dir, vault) = sample();
    client_says(
        dir.path(),
        "language = \"en\"\nnumber_format = \"1 234,56\"",
    );
    let file = draft(&vault);
    let mut inv = file.invoice.clone();
    inv.mode = Some("detailed".into());
    inv.lines[0].quantity = Some(2.5);
    inv.lines[0].rate = Some(58000);
    let file = match invoices::save(
        &vault,
        &file.path,
        inv,
        &file.revision,
        NOW,
        day("2026-12-08"),
    )
    .unwrap()
    {
        InvoiceSave::Saved { file } => *file,
        other => panic!("{other:?}"),
    };
    let text = pdf_text(&vault, &file.invoice);
    for word in ["2 650,00", "2,5", "580,00", "Date of issue"] {
        assert!(text.contains(word), "{word} in {text}");
    }

    // Sent, it keeps the formats it was sent in when the client's change.
    let sent = send(&vault, &file);
    client_says(
        dir.path(),
        "language = \"sr\"\nnumber_format = \"1,234.56\"",
    );
    let text = pdf_text(&vault, &sent.invoice);
    assert!(text.contains("Date of issue"), "{text}");
    assert!(text.contains("580,00"), "{text}");
}

// scenario: LANG-03
#[test]
fn a_labels_file_adds_a_language() {
    let (dir, vault) = sample();
    client_says(dir.path(), "language = \"de-DE\"");
    write(
        dir.path(),
        "templates/pdf/labels/de.toml",
        "invoice = \"RECHNUNG\"\ntotal = \"GESAMT\"\n\n[statement]\ntitle = \"KONTOAUSZUG\"\n",
    );
    let text = pdf_text(&vault, &draft(&vault).invoice);
    for word in ["RECHNUNG", "GESAMT", "Date of issue"] {
        assert!(text.contains(word), "{word} in {text}");
    }
    let codes: Vec<_> = languages(&vault)
        .unwrap()
        .into_iter()
        .map(|l| l.code)
        .collect();
    assert_eq!(codes, ["en", "sr", "de"]);

    // A word that isn't text is a mistake the PDF says, in the file it is in.
    write(dir.path(), "templates/pdf/labels/de.toml", "invoice = 3\n");
    let err = crate::pdf::invoice::prepare(&vault, &draft(&vault).invoice, day("2026-12-08"))
        .err()
        .unwrap()
        .to_string();
    assert!(err.contains("\"invoice\" should be text"), "{err}");
}

// scenario: LANG-04
#[test]
fn quotes_credit_notes_and_statements_follow_the_language() {
    let (dir, vault) = sample();
    client_says(dir.path(), "language = \"sr\"");
    let q = crate::quotes::new_draft(&vault, Some("example-tech"), NOW, day("2026-12-08")).unwrap();
    let text = pdf_text(&vault, &q.invoice);
    assert!(
        text.contains("PONUDA") && text.contains("Važi do"),
        "{text}"
    );

    let sent = send(&vault, &draft(&vault));
    let note =
        invoices::corrections::credit_note(&vault, &sent.path, NOW, day("2026-12-08")).unwrap();
    let text = pdf_text(&vault, &note.invoice);
    assert!(text.contains("KNJIŽNO ODOBRENJE"), "{text}");

    let p =
        crate::pdf::statement::prepare(&vault, "example-tech", "acme-studio", day("2027-01-08"))
            .unwrap();
    let text = crate::pdf::page_texts(&p.input()).unwrap().join("\n");
    for word in ["IZVOD OTVORENIH STAVKI", "PREOSTALO", "3.700,00", "dan"] {
        assert!(text.contains(word), "{word} in {text}");
    }
}

#[test]
fn late_days_in_serbian_take_the_right_form() {
    let w = crate::pdf::labels::serbian().statement;
    assert_eq!(w.late(1), "1 dan");
    assert_eq!(w.late(3), "3 dana");
    assert_eq!(w.late(11), "11 dana");
    assert_eq!(w.late(21), "21 dan");
    let w = crate::pdf::labels::english().statement;
    assert_eq!((w.late(1), w.late(21)), ("1 day".into(), "21 days".into()));
}

// scenario: LANG-05
#[test]
fn the_email_is_in_the_clients_language() {
    let (dir, vault) = sample();
    client_says(dir.path(), "language = \"sr\"");
    let file = draft(&vault);
    let e = crate::email::invoice::compose(
        &vault,
        &Memory::default(),
        &file.invoice,
        day("2026-12-08"),
    )
    .unwrap();
    assert!(e.subject.starts_with("Faktura "), "{}", e.subject);
    assert!(e.body.contains("na iznos od 3.700,00 EUR"), "{}", e.body);

    write(
        dir.path(),
        "templates/email/default.sr.md",
        "+++\nsubject = \"Moja faktura {{invoice.number}}\"\n+++\nZdravo\n",
    );
    let e = crate::email::invoice::compose(
        &vault,
        &Memory::default(),
        &file.invoice,
        day("2026-12-08"),
    )
    .unwrap();
    assert!(e.subject.starts_with("Moja faktura "), "{}", e.subject);
}

// scenario: LANG-06
#[test]
fn one_email_for_several_invoices_uses_the_clients_dates() {
    use crate::model::{Line, Period};
    let (dir, vault) = sample();
    client_says(
        dir.path(),
        "language = \"sr\"\ndate_format = \"D. MMMM YYYY.\"",
    );
    let month = |start: &str, end: &str| {
        let file =
            invoices::new_draft(&vault, Some("example-tech"), NOW, day("2026-12-08")).unwrap();
        let period = Period {
            start: start.into(),
            end: end.into(),
            ..Default::default()
        };
        let inv = crate::model::Invoice {
            period: Some(period),
            lines: vec![Line {
                description: "Work".into(),
                amount: 30000,
                ..Default::default()
            }],
            ..file.invoice.clone()
        };
        match invoices::save(
            &vault,
            &file.path,
            inv,
            &file.revision,
            NOW,
            day("2026-12-08"),
        )
        .unwrap()
        {
            InvoiceSave::Saved { file } => file.path,
            other => panic!("{other:?}"),
        }
    };
    let paths = vec![
        month("2026-11-01", "2026-11-30"),
        month("2026-12-01", "2026-12-31"),
    ];
    let e = crate::email::batch::compose_together(
        &vault,
        &Memory::default(),
        &paths,
        day("2026-12-08"),
    )
    .unwrap();
    assert!(
        e.body.contains("1. novembar 2026. – 31. decembar 2026."),
        "{}",
        e.body
    );
}

#[test]
fn number_formats_are_read_from_an_example() {
    let n = |e: &str| Numbers::parse(e).map(|n| n.amount(123456789, "EUR"));
    assert_eq!(n("1.234,56").as_deref(), Some("1.234.567,89"));
    assert_eq!(n("1 234,56").as_deref(), Some("1 234 567,89"));
    assert_eq!(n("1'234.56").as_deref(), Some("1'234'567.89"));
    assert_eq!(n("1234.56").as_deref(), Some("1234567.89"));
    assert_eq!(n("1,234,56"), None);
    assert_eq!(n("12.34"), None);
    assert_eq!(n(""), None);
    assert_eq!(Numbers::of_language("sr-Latn").amount(-5, "EUR"), "-0,05");
    assert_eq!(
        Numbers::of_language("en").amount(1234567, "JPY"),
        "1,234,567"
    );
}

// scenario: LANG-07
#[test]
fn the_form_shows_how_dates_and_amounts_will_print() {
    let settings = VaultSettings::default();
    let e = example(&settings, "sr", "DD.MM.YYYY.", "", day("2026-12-10"));
    assert_eq!(
        (e.date.as_str(), e.amount.as_str()),
        ("10.12.2026.", "1.450,00 EUR")
    );
    assert_eq!(e.problem, None);
    let e = example(&settings, "en", "", "1 234.56", day("2026-12-10"));
    assert_eq!(
        (e.date.as_str(), e.amount.as_str()),
        ("2026-12-10", "1 450.00 EUR")
    );
    let e = example(&settings, "en", "", "12,34", day("2026-12-10"));
    assert!(e.problem.is_some());
    assert_eq!(e.amount, "1,450.00 EUR");
}
