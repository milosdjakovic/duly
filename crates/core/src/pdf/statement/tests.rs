use std::fs;

use super::*;
use crate::invoices::payments::{self, NewPayment};
use crate::invoices::{self, InvoiceFile, InvoiceSave, IssueResult};
use crate::pdf::tests::{NOW, day, draft, sample};

/// A new draft (3,700.00 EUR) of `identity`, sent on `on`: due 21 days later.
fn sent_on(vault: &Vault, identity: &str, on: &str) -> InvoiceFile {
    let mut d = draft(vault);
    if identity != "acme-studio" {
        let mut inv = d.invoice.clone();
        inv.identity = Some(identity.into());
        d = match invoices::save(vault, &d.path, inv, &d.revision, NOW, day(on)).unwrap() {
            InvoiceSave::Saved { file } => *file,
            other => panic!("{other:?}"),
        };
    }
    match invoices::send(vault, &d.path, &d.revision, None, NOW, day(on), &|_| {
        Ok(None)
    })
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        IssueResult::Needs { .. } => {
            let first = crate::numbering::FirstNumber {
                seq: 1,
                pattern: "{{identity.prefix}}-{{seq}}/{{year}}".into(),
                seq_padding: None,
            };
            match invoices::send(
                vault,
                &d.path,
                &d.revision,
                Some(&first),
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
        other => panic!("{other:?}"),
    }
}

fn pay(vault: &Vault, f: &InvoiceFile, on: &str, amount: Option<i64>) {
    let new = NewPayment {
        date: on.into(),
        amount,
        ..Default::default()
    };
    match payments::record(vault, &f.path, &f.revision, new, NOW, day(on)).unwrap() {
        InvoiceSave::Saved { .. } => {}
        other => panic!("{other:?}"),
    }
}

fn text(vault: &Vault, client: &str, identity: &str) -> String {
    let p = prepare(vault, client, identity, day("2026-12-08")).unwrap();
    crate::pdf::page_texts(&p.input()).unwrap().join("\n")
}

// scenario: PAY-13
#[test]
fn a_statement_lists_what_the_client_still_owes() {
    let (_dir, vault) = sample();
    let late = sent_on(&vault, "acme-studio", "2026-09-14"); // due 5 October
    let part = sent_on(&vault, "acme-studio", "2026-11-30"); // due 21 December
    pay(&vault, &part, "2026-12-01", Some(100000));
    let paid = sent_on(&vault, "acme-studio", "2026-11-30");
    pay(&vault, &paid, "2026-12-01", None);
    let credited = sent_on(&vault, "acme-studio", "2026-11-30");
    crate::invoices::corrections::credit_note(&vault, &credited.path, NOW, day("2026-12-08"))
        .unwrap();
    draft(&vault);
    let number = |f: &InvoiceFile| f.invoice.number.clone().unwrap();

    let t = text(&vault, "example-tech", "acme-studio");
    assert!(t.contains("STATEMENT"), "{t}");
    assert!(
        t.contains("EXAMPLE TECHNOLOGIES LTD") && t.contains("ACME STUDIO DOO"),
        "{t}"
    );
    let (a, b) = (
        t.find(&number(&late)).unwrap(),
        t.find(&number(&part)).unwrap(),
    );
    assert!(a < b, "the earliest due first: {t}");
    assert!(!t.contains(&number(&paid)), "not the paid one: {t}");
    assert!(
        t.contains("05/10/2026") && t.contains("21/12/2026"),
        "due dates, as the client writes them: {t}"
    );
    assert!(t.contains("64 days"), "days late: {t}");
    assert!(
        t.contains("2,700.00"),
        "what's still owed on the part-paid one: {t}"
    );
    // The credited one counts whole as a sent invoice until its credit note is sent: it's a draft
    // credit note, so the invoice is still owed. Totals: 3,700 + 2,700 + 3,700.
    assert!(t.contains("10,100.00"), "owed in all: {t}");
    assert!(
        t.contains("3,700.00 EUR") || t.contains("EUR 3,700.00"),
        "late in all: {t}"
    );
}

// scenario: PAY-14
#[test]
fn a_statement_is_from_one_company() {
    let (dir, vault) = sample();
    let src = dir.path().join("identities/acme-studio");
    let dst = dir.path().join("identities/beta-works");
    fs::create_dir_all(&dst).unwrap();
    for e in fs::read_dir(&src).unwrap() {
        let e = e.unwrap();
        let text = fs::read(e.path()).unwrap();
        let text = String::from_utf8_lossy(&text)
            .replace("ACME STUDIO DOO", "BETA WORKS LLC")
            .replace("prefix = \"AS\"", "prefix = \"BW\"");
        fs::write(dst.join(e.file_name()), text).unwrap(); // allow-direct-write
    }
    let a = sent_on(&vault, "acme-studio", "2026-11-30");
    let b = sent_on(&vault, "beta-works", "2026-11-30");
    let from = companies(&vault, "example-tech", day("2026-12-08")).unwrap();
    let ids: Vec<_> = from.iter().map(|f| f.identity.as_str()).collect();
    assert_eq!(ids, ["acme-studio", "beta-works"]);
    assert_eq!(from[1].name, "BETA WORKS LLC");
    let t = text(&vault, "example-tech", "beta-works");
    assert!(
        t.contains("BETA WORKS LLC") && !t.contains("ACME STUDIO DOO"),
        "{t}"
    );
    assert!(t.contains(&b.invoice.number.clone().unwrap()));
    assert!(!t.contains(&a.invoice.number.clone().unwrap()));
    // Nothing open from a company: no statement, and it says why.
    assert!(
        companies(&vault, "nobody", day("2026-12-08"))
            .unwrap()
            .is_empty()
    );
    let none = prepare(&vault, "example-tech", "nobody", day("2026-12-08"));
    assert!(none.is_err());
}

// scenario: PAY-15
#[test]
fn my_own_statement_template_is_used() {
    let (dir, vault) = sample();
    sent_on(&vault, "acme-studio", "2026-11-30");
    fs::create_dir_all(dir.path().join("templates/pdf")).unwrap();
    fs::write(
        // allow-direct-write
        dir.path().join("templates/pdf/statement.typ"),
        "#let d = json(\"/data.json\")\nMY OWN STATEMENT for #d.to.name",
    )
    .unwrap();
    let t = text(&vault, "example-tech", "acme-studio");
    assert!(
        t.contains("MY OWN STATEMENT for EXAMPLE TECHNOLOGIES LTD"),
        "{t}"
    );
}
