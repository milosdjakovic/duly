use std::fs;

use super::*;
use crate::invoices::payments::{self, NewPayment};
use crate::invoices::{InvoiceFile, InvoiceSave, IssueResult};
use crate::pdf::tests::{NOW, day, draft, sample};

/// A new draft (3,700.00 EUR) sent on `on`.
fn sent_on(vault: &Vault, on: &str) -> InvoiceFile {
    let d = draft(vault);
    match invoices::send(vault, &d.path, &d.revision, None, NOW, day(on), &|_| {
        Ok(None)
    })
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn pay(vault: &Vault, f: &InvoiceFile, on: &str, amount: Option<i64>) {
    let new = NewPayment {
        date: on.into(),
        amount,
        method: None,
        note: None,
        ..Default::default()
    };
    match payments::record(vault, &f.path, &f.revision, new, NOW, day(on)).unwrap() {
        InvoiceSave::Saved { .. } => {}
        other => panic!("{other:?}"),
    }
}

// scenario: DASH-01
#[test]
fn dash_01_who_owes_what_what_is_late_and_the_year_in_numbers() {
    let (dir, vault) = sample();
    sent_on(&vault, "2026-09-14"); // due 5 Oct: late
    let part = sent_on(&vault, "2026-12-08");
    pay(&vault, &part, "2026-12-08", Some(100000));
    let full = sent_on(&vault, "2026-12-08");
    pay(&vault, &full, "2026-12-08", None);
    draft(&vault);
    fs::create_dir_all(dir.path().join("schedules")).unwrap();
    fs::write( // allow-direct-write
        dir.path().join("schedules/weekly.toml"),
        "client = \"example-tech\"\ncadence = \"weekly\"\nstarts_on = \"2026-11-16\"\n[[lines]]\nservice = \"software-development\"\n",
    )
    .unwrap();

    // Made on demand: never "to bill".
    fs::write( // allow-direct-write
        dir.path().join("schedules/now-and-then.toml"),
        "client = \"example-tech\"\ncadence = \"none\"\n[[lines]]\nservice = \"software-development\"\n",
    )
    .unwrap();
    let d = build(&vault, day("2026-12-08")).unwrap();
    assert_eq!(d.year, 2026);
    assert_eq!(d.to_bill.len(), 1);
    assert_eq!(d.to_bill[0].to_bill.len(), 3, "16, 23 and 30 Nov");
    assert_eq!(d.drafts.len(), 1);

    assert_eq!(d.late.len(), 1);
    assert_eq!(d.late[0].days, 64);
    assert_eq!(d.late[0].card.owed, 370000);

    assert_eq!(
        d.unpaid,
        [ClientOwed {
            client_name: "EXAMPLE TECHNOLOGIES LTD".into(),
            currency: "EUR".into(),
            owed: 370000 + 270000,
            count: 2,
            overdue: 370000,
        }]
    );

    assert_eq!(d.totals.len(), 1);
    let t = &d.totals[0];
    assert_eq!(t.currency, "EUR");
    assert_eq!(t.billed, 3 * 370000);
    assert_eq!(t.received, 100000 + 370000);
    assert_eq!(t.open, 640000);
    assert_eq!(t.overdue, 370000);
    assert_eq!(t.billed_by_month[8], 370000);
    assert_eq!(t.billed_by_month[11], 740000);
    assert_eq!(t.received_by_month[11], 470000);
    assert_eq!(t.received_by_month.iter().sum::<i64>(), t.received);
}

// scenario: DASH-05
#[test]
fn dash_05_due_soon_lists_unpaid_invoices_due_in_the_next_two_weeks_nearest_first() {
    let (_dir, vault) = sample();
    let sooner = sent_on(&vault, "2026-11-20"); // due 11 Dec: 3 days
    let paid = sent_on(&vault, "2026-11-20");
    let later = sent_on(&vault, "2026-11-25"); // due 16 Dec: 8 days
    pay(&vault, &paid, "2026-12-01", None);
    sent_on(&vault, "2026-12-08"); // due 29 Dec: too far
    let d = build(&vault, day("2026-12-08")).unwrap();
    let soon: Vec<_> = d
        .due_soon
        .iter()
        .map(|l| (l.card.path.clone(), l.days))
        .collect();
    assert_eq!(soon, [(sooner.path, 3), (later.path, 8)]);
    assert!(d.late.iter().all(|l| l.card.path != paid.path));
}

// scenario: DASH-02
#[test]
fn dash_02_last_years_invoices_count_as_owed_but_not_in_this_years_totals() {
    let (_dir, vault) = sample();
    let old = sent_on(&vault, "2026-12-01");
    pay(&vault, &old, "2026-12-20", Some(70000));
    let d = build(&vault, day("2027-01-15")).unwrap();
    assert_eq!(d.year, 2027);
    let t = &d.totals[0];
    assert_eq!((t.billed, t.received), (0, 0));
    assert_eq!(t.open, 300000);
    assert_eq!(d.unpaid[0].owed, 300000);
}

#[test]
fn an_empty_vault_has_an_empty_dashboard() {
    let dir = tempfile::tempdir().unwrap();
    let vault = Vault::new(crate::vault::FileVault::open(dir.path()).unwrap());
    let d = build(&vault, day("2026-12-08")).unwrap();
    assert!(d.to_bill.is_empty() && d.drafts.is_empty() && d.late.is_empty());
    assert!(d.unpaid.is_empty() && d.totals.is_empty());
}
