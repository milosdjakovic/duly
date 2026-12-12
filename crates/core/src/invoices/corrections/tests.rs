use super::*;
use crate::invoices::payments::{self, NewPayment};
use crate::invoices::{self, InvoiceFile, IssueResult};
use crate::pdf::tests::{NOW, day, draft, sample};

const TODAY: &str = "2026-12-08";

fn sent(vault: &Vault) -> InvoiceFile {
    let d = draft(vault);
    match invoices::send(vault, &d.path, &d.revision, None, NOW, day(TODAY), &|_| {
        Ok(None)
    })
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn saved(r: InvoiceSave) -> InvoiceFile {
    match r {
        InvoiceSave::Saved { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn last(f: &InvoiceFile) -> (String, Option<String>) {
    let h = f.invoice.history.last().unwrap();
    (h.event.clone(), h.detail.clone())
}

// scenario: PAY-07
#[test]
fn a_cancelled_invoice_keeps_its_number_and_file_and_isnt_owed() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let billed = |v: &Vault| -> i64 {
        let d = crate::dashboard::build(v, day(TODAY)).unwrap();
        d.totals.iter().map(|t| t.billed).sum()
    };
    let before = billed(&vault);
    let done = saved(
        cancel(
            &vault,
            &f.path,
            &f.revision,
            " Sent to the wrong client ",
            NOW,
            day(TODAY),
        )
        .unwrap(),
    );
    assert_eq!(done.path, f.path);
    assert_eq!(done.invoice.status, "cancelled");
    assert_eq!(done.invoice.number, f.invoice.number);
    assert_eq!(done.owed, 0);
    assert!(!done.overdue);
    assert_eq!(
        last(&done),
        ("cancelled".into(), Some("Sent to the wrong client".into()))
    );
    // Not in the year's numbers, not owed by the client.
    let d = crate::dashboard::build(&vault, day(TODAY)).unwrap();
    assert!(d.unpaid.is_empty());
    assert_eq!(
        billed(&vault),
        before - f.invoice.totals.as_ref().unwrap().total
    );
    // Once is enough.
    let err = cancel(&vault, &done.path, &done.revision, "", NOW, day(TODAY)).unwrap_err();
    assert!(err.to_string().contains("cancelled already"), "{err}");
}

// scenario: PAY-08
#[test]
fn nothing_paid_is_the_condition_for_cancelling_or_unlocking() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let new = NewPayment {
        date: TODAY.into(),
        amount: Some(100),
        method: None,
        note: None,
        ..Default::default()
    };
    let f = saved(payments::record(&vault, &f.path, &f.revision, new, NOW, day(TODAY)).unwrap());
    for err in [
        cancel(&vault, &f.path, &f.revision, "why", NOW, day(TODAY)).unwrap_err(),
        unlock(&vault, &f.path, &f.revision, "why", NOW, day(TODAY)).unwrap_err(),
    ] {
        assert!(
            err.to_string().contains("Take the payment back first"),
            "{err}"
        );
    }
    let d = draft(&vault);
    let err = cancel(&vault, &d.path, &d.revision, "", NOW, day(TODAY)).unwrap_err();
    assert!(
        err.to_string().contains("A draft can't be cancelled"),
        "{err}"
    );
    // Read before a change on disk: nothing happens.
    assert_eq!(
        cancel(&vault, &f.path, "old", "why", NOW, day(TODAY)).unwrap(),
        InvoiceSave::ChangedOnDisk
    );
}

// scenario: PAY-09
#[test]
fn an_unlocked_invoice_can_be_fixed_and_sent_again_with_its_number() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let err = unlock(&vault, &f.path, &f.revision, "  ", NOW, day(TODAY)).unwrap_err();
    assert!(err.to_string().contains("Say why"), "{err}");
    let open = saved(unlock(&vault, &f.path, &f.revision, "Wrong hours", NOW, day(TODAY)).unwrap());
    assert_eq!(open.invoice.status, "issued");
    assert_eq!(last(&open), ("unlocked".into(), Some("Wrong hours".into())));

    // Fixed like a numbered invoice not sent, then sent with the same number.
    let mut inv = open.invoice.clone();
    inv.lines[0].description = "Fixed".into();
    let fixed =
        saved(invoices::save(&vault, &open.path, inv, &open.revision, NOW, day(TODAY)).unwrap());
    let err = unlock(&vault, &fixed.path, &fixed.revision, "x", NOW, day(TODAY)).unwrap_err();
    assert!(err.to_string().contains("can be changed already"), "{err}");
    let again = match invoices::send(
        &vault,
        &fixed.path,
        &fixed.revision,
        None,
        NOW,
        day(TODAY),
        &|_| Ok(None),
    )
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    };
    assert_eq!(again.invoice.number, f.invoice.number);
    assert_eq!(again.invoice.status, "sent");
    assert_eq!(again.invoice.lines[0].description, "Fixed");
    // A second unlock while it's open says it's open already.
    let err = unlock(&vault, &again.path, &again.revision, "x", NOW, day(TODAY));
    assert!(err.is_ok(), "sent again, it can be unlocked again");
}

fn send_it(vault: &Vault, f: &InvoiceFile) -> InvoiceFile {
    match invoices::send(vault, &f.path, &f.revision, None, NOW, day(TODAY), &|_| {
        Ok(None)
    })
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

// scenario: PAY-10
#[test]
fn a_credit_note_starts_as_a_copy_of_the_invoice_it_corrects() {
    let (_dir, vault) = sample();
    // An invoice for a period.
    let d = draft(&vault);
    let mut inv = d.invoice.clone();
    inv.period = Some(crate::model::Period {
        start: "2026-11-16".into(),
        end: "2026-11-20".into(),
        ..Default::default()
    });
    let d = saved(invoices::save(&vault, &d.path, inv, &d.revision, NOW, day(TODAY)).unwrap());
    let f = send_it(&vault, &d);
    assert!(f.invoice.period.is_some());
    let note = credit_note(&vault, &f.path, NOW, day(TODAY)).unwrap();
    assert!(note.path.starts_with("drafts/"));
    let inv = &note.invoice;
    assert!(inv.is_credit_note());
    assert_eq!(inv.credits, f.invoice.number);
    assert_eq!(inv.client, f.invoice.client);
    assert_eq!(inv.identity, f.invoice.identity);
    assert_eq!(inv.currency, f.invoice.currency);
    assert_eq!(inv.period, f.invoice.period);
    let words: Vec<_> = inv
        .lines
        .iter()
        .map(|l| (l.description.clone(), l.amount))
        .collect();
    let was: Vec<_> = f
        .invoice
        .lines
        .iter()
        .map(|l| (l.description.clone(), l.amount))
        .collect();
    assert_eq!(words, was);
    assert_eq!(
        note.computed.totals.total,
        f.invoice.totals.as_ref().unwrap().total
    );
    // Numbered in the client's series when sent.
    let n = send_it(&vault, &note);
    assert_eq!(n.invoice.number.as_deref(), Some("AS-39/2026"));
    assert!(n.invoice.is_credit_note());
    // Only from a sent invoice; not from a draft or another credit note.
    let d = draft(&vault);
    assert!(credit_note(&vault, &d.path, NOW, day(TODAY)).is_err());
    assert!(credit_note(&vault, &n.path, NOW, day(TODAY)).is_err());
}

// scenario: PAY-11
#[test]
fn a_sent_credit_note_lowers_what_is_owed_and_billed() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let total = f.invoice.totals.as_ref().unwrap().total;
    let billed = |v: &Vault| -> i64 {
        let d = crate::dashboard::build(v, day(TODAY)).unwrap();
        d.totals.iter().map(|t| t.billed).sum()
    };
    let before = billed(&vault);
    let note = credit_note(&vault, &f.path, NOW, day(TODAY)).unwrap();
    let mut inv = note.invoice.clone();
    inv.lines.truncate(1);
    inv.lines[0].quantity = None;
    inv.lines[0].rate = None;
    inv.lines[0].amount = 30000;
    let note =
        match invoices::save(&vault, &note.path, inv, &note.revision, NOW, day(TODAY)).unwrap() {
            InvoiceSave::Saved { file } => *file,
            other => panic!("{other:?}"),
        };
    // A draft credit note changes nothing yet.
    assert_eq!(
        invoices::load(&vault, &f.path, day(TODAY)).unwrap().owed,
        total
    );
    let n = send_it(&vault, &note);
    assert_eq!(n.owed, 0, "a credit note is owed nothing");
    assert_eq!(
        invoices::load(&vault, &f.path, day(TODAY)).unwrap().owed,
        total - 30000
    );
    let cards = invoices::list(&vault, day(TODAY)).unwrap();
    let card = cards.iter().find(|c| c.path == f.path).unwrap();
    assert_eq!(card.owed, total - 30000);
    assert_eq!(billed(&vault), before - 30000);
    // It can't be paid, and the invoice can't be paid more than is left.
    let pay = |path: &str, rev: &str, amount| {
        payments::record(
            &vault,
            path,
            rev,
            NewPayment {
                date: TODAY.into(),
                amount: Some(amount),
                method: None,
                note: None,
                ..Default::default()
            },
            NOW,
            day(TODAY),
        )
    };
    let err = pay(&n.path, &n.revision, 100).unwrap_err();
    assert!(
        err.to_string().contains("A credit note isn't paid"),
        "{err}"
    );
    let f = invoices::load(&vault, &f.path, day(TODAY)).unwrap();
    assert!(pay(&f.path, &f.revision, total).is_err());
    let paid = saved(pay(&f.path, &f.revision, total - 30000).unwrap());
    assert_eq!(paid.invoice.status, "paid");
    assert_eq!(paid.owed, 0);
}

#[test]
fn a_credit_note_keeps_a_tax_chosen_by_hand_and_leaves_the_rest_automatic() {
    let (_dir, vault) = sample();
    let d = draft(&vault);
    let mut inv = d.invoice.clone();
    inv.lines[0].tax = Some(crate::model::LineTax {
        code: "rs-standard".into(),
        ..Default::default()
    });
    let d = saved(invoices::save(&vault, &d.path, inv, &d.revision, NOW, day(TODAY)).unwrap());
    let f = send_it(&vault, &d);
    let note = credit_note(&vault, &f.path, NOW, day(TODAY)).unwrap();
    let codes: Vec<_> = note
        .invoice
        .lines
        .iter()
        .map(|l| l.tax.as_ref().map(|t| t.code.clone()))
        .collect();
    assert_eq!(codes[0].as_deref(), Some("rs-standard"));
    assert!(codes[1..].iter().all(Option::is_none), "{codes:?}");
    assert_eq!(
        note.computed.totals.total,
        f.invoice.totals.as_ref().unwrap().total
    );
}

/// A credit note for `amount` on the sent invoice `f`, as a draft.
fn note_for(vault: &Vault, f: &InvoiceFile, amount: i64) -> InvoiceFile {
    let note = credit_note(vault, &f.path, NOW, day(TODAY)).unwrap();
    let mut inv = note.invoice.clone();
    inv.lines.truncate(1);
    inv.lines[0].quantity = None;
    inv.lines[0].rate = None;
    inv.lines[0].amount = amount;
    saved(invoices::save(vault, &note.path, inv, &note.revision, NOW, day(TODAY)).unwrap())
}

fn pay(vault: &Vault, f: &InvoiceFile, amount: i64) -> InvoiceFile {
    let f = invoices::load(vault, &f.path, day(TODAY)).unwrap();
    let new = NewPayment {
        date: TODAY.into(),
        amount: Some(amount),
        method: None,
        note: None,
        ..Default::default()
    };
    saved(payments::record(vault, &f.path, &f.revision, new, NOW, day(TODAY)).unwrap())
}

fn reload(vault: &Vault, f: &InvoiceFile) -> InvoiceFile {
    invoices::load(vault, &f.path, day(TODAY)).unwrap()
}

// scenario: PAY-11
#[test]
fn the_invoices_status_follows_its_credit_notes() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let total = f.invoice.totals.as_ref().unwrap().total;
    // A credit note for all of it: paid, nothing owed.
    let n = send_it(&vault, &note_for(&vault, &f, total));
    let inv = reload(&vault, &f);
    assert_eq!((inv.invoice.status.as_str(), inv.owed), ("paid", 0));
    assert_eq!(last(&inv), ("credited".into(), n.invoice.number.clone()));
    // Cancelled, the credit note no longer counts: owed again.
    let n = saved(cancel(&vault, &n.path, &n.revision, "wrong", NOW, day(TODAY)).unwrap());
    let inv = reload(&vault, &f);
    assert_eq!((inv.invoice.status.as_str(), inv.owed), ("sent", total));
    assert_eq!(
        last(&inv),
        ("credit_removed".into(), n.invoice.number.clone())
    );

    // Part paid, a credit note for the rest: paid.
    let (_dir, vault) = sample();
    let f = sent(&vault);
    pay(&vault, &f, 10000);
    send_it(&vault, &note_for(&vault, &f, total - 10000));
    let inv = reload(&vault, &f);
    assert_eq!((inv.invoice.status.as_str(), inv.owed), ("paid", 0));

    // Paid after a credit note; the credit note unlocked: part paid, the rest owed, not paid.
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let n = send_it(&vault, &note_for(&vault, &f, 1000));
    pay(&vault, &f, total - 1000);
    assert_eq!(reload(&vault, &f).invoice.status, "paid");
    saved(unlock(&vault, &n.path, &n.revision, "typo", NOW, day(TODAY)).unwrap());
    let inv = reload(&vault, &f);
    assert_eq!(
        (inv.invoice.status.as_str(), inv.owed),
        ("partially_paid", 1000)
    );
}

// scenario: PAY-08
#[test]
fn an_invoice_with_a_credit_note_is_neither_cancelled_nor_unlocked() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    send_it(&vault, &note_for(&vault, &f, 1000));
    let f = reload(&vault, &f);
    for err in [
        cancel(&vault, &f.path, &f.revision, "x", NOW, day(TODAY)).unwrap_err(),
        unlock(&vault, &f.path, &f.revision, "x", NOW, day(TODAY)).unwrap_err(),
    ] {
        assert!(
            err.to_string().contains("Cancel the credit note first"),
            "{err}"
        );
    }
    assert_eq!(f.credited, 1000);
}

/// Sends a draft, giving back what stops it.
fn try_send(vault: &Vault, f: &InvoiceFile) -> String {
    match invoices::send(vault, &f.path, &f.revision, None, NOW, day(TODAY), &|_| {
        Ok(None)
    })
    .unwrap()
    {
        IssueResult::Problem { message } => message,
        other => panic!("{other:?}"),
    }
}

// scenario: PAY-10
#[test]
fn a_credit_note_is_sent_only_for_an_open_invoice_and_what_is_left_on_it() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let total = f.invoice.totals.as_ref().unwrap().total;
    send_it(&vault, &note_for(&vault, &f, 1000));
    // More than is left.
    let big = note_for(&vault, &f, total - 999);
    assert!(try_send(&vault, &big).contains("more than is left to correct"));
    // Another currency, or another client.
    let other = note_for(&vault, &f, 100);
    let mut inv = other.invoice.clone();
    inv.currency = Some("USD".into());
    let other =
        saved(invoices::save(&vault, &other.path, inv, &other.revision, NOW, day(TODAY)).unwrap());
    assert!(try_send(&vault, &other).contains("client and currency"));
    // The invoice was cancelled meanwhile (its credit note cancelled first).
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let late = note_for(&vault, &f, 100);
    saved(cancel(&vault, &f.path, &f.revision, "x", NOW, day(TODAY)).unwrap());
    assert!(try_send(&vault, &late).contains("isn't sent now"));
    // What a credit note corrects stays as it was made.
    let mut inv = late.invoice.clone();
    inv.credits = Some("EX-99/26".into());
    inv.kind = None;
    let kept =
        saved(invoices::save(&vault, &late.path, inv, &late.revision, NOW, day(TODAY)).unwrap());
    assert!(kept.invoice.is_credit_note());
    assert_eq!(kept.invoice.credits, f.invoice.number);
}

#[test]
fn credit_notes_count_only_for_their_own_companys_invoice() {
    let (_dir, vault) = sample();
    let f = sent(&vault);
    let n = send_it(&vault, &note_for(&vault, &f, 1000));
    let mut lookalike = f.invoice.clone();
    lookalike.identity = Some("another-company".into());
    let mut c = std::collections::BTreeMap::new();
    c.insert(
        payments::key(&n.invoice)
            .map(|(i, _)| (i, f.invoice.number.clone().unwrap()))
            .unwrap(),
        (n.invoice.currency.clone(), 1000),
    );
    assert_eq!(payments::credited_from(&c, &f.invoice), 1000);
    assert_eq!(payments::credited_from(&c, &lookalike), 0);
    let mut other_currency = f.invoice.clone();
    other_currency.currency = Some("USD".into());
    assert_eq!(payments::credited_from(&c, &other_currency), 0);
}
