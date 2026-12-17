use std::fs;

use super::*;
use crate::invoices::{IssueResult, load, save, send};
use crate::model::{InvoiceBlock, Line};
use crate::testing::{day, sample};

const NOW: &str = "2026-12-10T10:00:00+01:00";
const TODAY: &str = "2026-12-10";

fn saved(r: InvoiceSave) -> InvoiceFile {
    match r {
        InvoiceSave::Saved { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn line(description: &str, amount: i64) -> Line {
    Line {
        description: description.into(),
        amount,
        ..Default::default()
    }
}

/// A quote for Example Tech with `lines`, saved, not sent.
fn quote(vault: &Vault, lines: Vec<Line>) -> InvoiceFile {
    let file = new_draft(vault, Some("example-tech"), NOW, day(TODAY)).unwrap();
    let inv = Invoice {
        lines,
        ..file.invoice.clone()
    };
    saved(save(vault, &file.path, inv, &file.revision, NOW, day(TODAY)).unwrap())
}

/// Sends `file` on `on`, without a PDF.
fn sent_on(vault: &Vault, file: &InvoiceFile, on: &str) -> InvoiceFile {
    match send(
        vault,
        &file.path,
        &file.revision,
        None,
        NOW,
        day(on),
        &|_| Ok(None),
    )
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

// scenario: QUOTE-01
#[test]
fn a_quote_is_never_money_owed() {
    let (_d, v) = sample();
    let next = || {
        let draft = invoices::new_draft(&v, Some("example-tech"), NOW, day(TODAY)).unwrap();
        let n = draft.computed.number.clone();
        invoices::delete_draft(&v, &draft.path).unwrap();
        n
    };
    let before = next();
    let board = crate::dashboard::build(&v, day(TODAY)).unwrap();
    let statement = crate::pdf::statement::companies(&v, "example-tech", day(TODAY)).unwrap();
    let q = sent_on(&v, &quote(&v, vec![line("Website", 150000)]), TODAY);
    assert_eq!(q.invoice.status, "sent");
    assert_eq!((q.owed, q.overdue), (0, false));
    assert!(
        invoices::list(&v, day(TODAY))
            .unwrap()
            .iter()
            .all(|c| !c.path.starts_with("quotes/"))
    );
    assert_eq!(crate::dashboard::build(&v, day(TODAY)).unwrap(), board);
    assert_eq!(next(), before);
    // Nothing owed on it: no payment, no credit note, no statement.
    let pay = invoices::payments::record(
        &v,
        &q.path,
        &q.revision,
        Default::default(),
        NOW,
        day(TODAY),
    );
    assert!(pay.is_err(), "{pay:?}");
    assert_eq!(
        crate::pdf::statement::companies(&v, "example-tech", day(TODAY)).unwrap(),
        statement
    );
    let late = load(&v, &q.path, day("2027-03-01")).unwrap();
    assert!(!late.overdue);
}

// scenario: QUOTE-02
#[test]
fn sending_numbers_a_quote_in_its_own_series() {
    let (_d, v) = sample();
    let first = sent_on(&v, &quote(&v, vec![line("Website", 150000)]), TODAY);
    let second = sent_on(&v, &quote(&v, vec![line("Logo", 50000)]), TODAY);
    assert_eq!(first.invoice.number.as_deref(), Some("Q-01/2026"));
    assert_eq!(second.invoice.number.as_deref(), Some("Q-02/2026"));
    // In place, sent and locked.
    assert!(first.path.starts_with("quotes/"));
    assert_eq!(first.invoice.kind.as_deref(), Some("quote"));
    let edit = save(
        &v,
        &first.path,
        first.invoice.clone(),
        &first.revision,
        NOW,
        day(TODAY),
    );
    assert!(format!("{edit:?}").contains("quote was sent"), "{edit:?}");
    // The draft's preview shows the number it will get.
    let third = quote(&v, vec![line("Hosting", 1000)]);
    assert_eq!(third.computed.number.as_deref(), Some("Q-03/2026"));

    // A company's own pattern.
    let (dir, v) = sample();
    let company = dir.path().join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&company).unwrap();
    let text = text.replacen(
        "[numbering]\n",
        "[numbering]\nquote_pattern = \"QT-{{seq}}\"\n",
        1,
    );
    assert!(text.contains("quote_pattern"));
    fs::write(&company, text).unwrap(); // allow-direct-write
    let own = sent_on(&v, &quote(&v, vec![line("Logo", 50000)]), TODAY);
    assert_eq!(own.invoice.number.as_deref(), Some("QT-1"));
}

// scenario: QUOTE-03
#[test]
fn a_quotes_pdf_is_titled_quote_with_valid_until_and_no_bank_details() {
    let (dir, v) = sample();
    let q = sent_on(&v, &quote(&v, vec![line("Website", 150000)]), TODAY);
    let out = crate::pdf::invoice::output_path(&v, dir.path(), &q.invoice).unwrap();
    assert!(
        out.ends_with("output/acme-studio/quotes/2026/q-01-2026.pdf"),
        "{}",
        out.display()
    );
    let data = crate::pdf::invoice::prepare(&v, &q.invoice, day(TODAY))
        .unwrap()
        .data;
    assert_eq!(data["labels"]["invoice"], "QUOTE");
    assert_eq!(data["labels"]["number"], "Quote no.");
    assert_eq!(data["labels"]["due_date"], "Valid until");
    assert_eq!(data["due_date"], "09/01/2027");
    assert_eq!(data["payment"], serde_json::json!([]));
    assert!(
        crate::pdf::invoice::pdf(&v, &q.invoice, day(TODAY))
            .unwrap()
            .starts_with(b"%PDF")
    );
}

// scenario: QUOTE-04
#[test]
fn a_new_quote_is_valid_for_30_days_and_that_can_change() {
    let (_d, v) = sample();
    let q = quote(&v, vec![line("Website", 150000)]);
    assert_eq!(q.computed.due_date.as_deref(), Some("2027-01-09"));
    let inv = Invoice {
        valid_until: Some("2027-02-01".into()),
        ..q.invoice.clone()
    };
    let q = saved(save(&v, &q.path, inv, &q.revision, NOW, day(TODAY)).unwrap());
    assert_eq!(q.computed.due_date.as_deref(), Some("2027-02-01"));
    let q = sent_on(&v, &q, TODAY);
    assert_eq!(q.invoice.valid_until.as_deref(), Some("2027-02-01"));
    assert_eq!(q.invoice.due_date, None);
}

// scenario: QUOTE-05
#[test]
fn a_quote_is_accepted_declined_or_expired() {
    let (_d, v) = sample();
    let q = sent_on(&v, &quote(&v, vec![line("Website", 150000)]), "2026-11-01");
    let row = |path: &str, on: &str| {
        list(&v, day(on))
            .unwrap()
            .into_iter()
            .find(|c| c.path == path)
            .unwrap()
    };
    assert_eq!(q.invoice.valid_until.as_deref(), Some("2026-12-01"));
    let r = row(&q.path, "2026-12-01");
    assert_eq!((r.status.as_str(), r.expired), ("sent", false));
    assert!(row(&q.path, TODAY).expired);
    let a = saved(answer(&v, &q.path, &q.revision, true, NOW, day(TODAY)).unwrap());
    let r = row(&q.path, TODAY);
    assert_eq!((r.status.as_str(), r.expired), ("accepted", false));
    assert_eq!(a.invoice.history.last().unwrap().event, "accepted");
    let d = saved(answer(&v, &a.path, &a.revision, false, NOW, day(TODAY)).unwrap());
    assert_eq!(row(&q.path, TODAY).status, "declined");
    assert_eq!(d.invoice.history.last().unwrap().event, "declined");
    // A draft has nothing to answer.
    let draft = quote(&v, vec![line("Logo", 1000)]);
    assert!(answer(&v, &draft.path, &draft.revision, true, NOW, day(TODAY)).is_err());
    // Drafts list first.
    assert_eq!(list(&v, day(TODAY)).unwrap()[0].path, draft.path);
}

// scenario: QUOTE-06
#[test]
fn make_invoice_turns_a_quote_into_an_invoice_draft() {
    let (_d, v) = sample();
    let q = quote(
        &v,
        vec![
            Line {
                description: "Design".into(),
                quantity: Some(2.0),
                unit: Some("day".into()),
                rate: Some(40000),
                amount: 80000,
                ..Default::default()
            },
            line("Hosting", 12000),
        ],
    );
    let inv = Invoice {
        notes: Some("Thank you".into()),
        add_blocks: vec!["purpose-code".into()],
        blocks: vec![InvoiceBlock {
            text: Some("Written for this one".into()),
            ..Default::default()
        }],
        ..q.invoice.clone()
    };
    let q = saved(save(&v, &q.path, inv, &q.revision, NOW, day(TODAY)).unwrap());
    let q = sent_on(&v, &q, TODAY);
    let Made::Made { draft, quote: made } =
        make_invoice(&v, &q.path, &q.revision, NOW, day(TODAY)).unwrap()
    else {
        panic!()
    };
    assert!(draft.path.starts_with("drafts/"), "{}", draft.path);
    let d = &draft.invoice;
    assert_eq!(d.status, "draft");
    assert_eq!(d.kind, None);
    assert_eq!(d.client.as_deref(), Some("example-tech"));
    assert_eq!(d.identity, q.invoice.identity);
    assert_eq!(d.currency, q.invoice.currency);
    assert_eq!(d.quote.as_deref(), Some("Q-01/2026"));
    assert_eq!(d.notes.as_deref(), Some("Thank you"));
    assert_eq!(d.add_blocks, vec!["purpose-code".to_owned()]);
    assert_eq!(d.blocks.len(), 1);
    assert_eq!(d.blocks[0].text.as_deref(), Some("Written for this one"));
    assert_eq!(d.lines.len(), 2);
    assert_eq!(
        (d.lines[0].quantity, d.lines[0].rate, d.lines[0].amount),
        (Some(2.0), Some(40000), 80000)
    );
    assert_eq!(draft.computed.totals.total, q.computed.totals.total);
    assert_eq!(d.number, None);
    assert_eq!(made.invoice.status, "invoiced");
    let last = made.invoice.history.last().unwrap();
    assert_eq!(
        (last.event.as_str(), last.detail.as_deref()),
        ("invoiced", Some(draft.path.as_str()))
    );
    // A stale revision changes nothing.
    assert_eq!(
        make_invoice(&v, &q.path, &q.revision, NOW, day(TODAY)).unwrap(),
        Made::ChangedOnDisk
    );
    // A draft quote isn't made into an invoice.
    let other = quote(&v, vec![line("Logo", 1000)]);
    assert!(make_invoice(&v, &other.path, &other.revision, NOW, day(TODAY)).is_err());
}

// scenario: QUOTE-07
#[test]
fn a_quote_is_emailed_with_the_quote_template() {
    let (dir, v) = sample();
    let secrets = crate::email::secrets::Memory::default();
    let q = quote(&v, vec![line("Website", 150000)]);
    let email = crate::email::invoice::compose(&v, &secrets, &q.invoice, day(TODAY)).unwrap();
    assert!(
        email.subject.starts_with("Quote Q-01/2026"),
        "{}",
        email.subject
    );
    assert!(email.body.contains("valid until"), "{}", email.body);
    let own = dir.path().join("templates/email/quote.md");
    fs::create_dir_all(own.parent().unwrap()).unwrap();
    fs::write(
        &own,
        "+++\nsubject = \"Our offer {{invoice.number}}\"\n+++\nHi\n",
    )
    .unwrap(); // allow-direct-write
    let email = crate::email::invoice::compose(&v, &secrets, &q.invoice, day(TODAY)).unwrap();
    assert_eq!(email.subject, "Our offer Q-01/2026");
}

// scenario: QUOTE-08
#[test]
fn only_a_draft_quote_is_deleted() {
    let (dir, v) = sample();
    let draft = quote(&v, vec![line("Logo", 1000)]);
    let sent = sent_on(&v, &quote(&v, vec![line("Website", 150000)]), TODAY);
    invoices::delete_draft(&v, &draft.path).unwrap();
    assert!(!dir.path().join(&draft.path).exists());
    let e = invoices::delete_draft(&v, &sent.path).unwrap_err();
    assert!(e.to_string().contains("declined"), "{e}");
    assert!(dir.path().join(&sent.path).exists());
}
