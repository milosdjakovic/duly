use std::fs;

use super::*;
use crate::pdf::tests::{day, sample};

/// Writes an invoice file of the company `company` straight into the vault.
fn put(dir: &std::path::Path, name: &str, company: &str, body: &str) {
    let path = dir.join(format!("invoices/{company}/2026/{name}.toml"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!("identity = \"{company}\"\nclient = \"example-tech\"\n{body}"),
    )
    .unwrap(); // allow-direct-write
}

fn line(amount: i64, code: Option<&str>) -> String {
    match code {
        Some(c) => format!(
            "\n[[lines]]\ndescription = \"x\"\namount = {amount}\ntax = {{ code = \"{c}\" }}\n"
        ),
        None => format!("\n[[lines]]\ndescription = \"x\"\namount = {amount}\n"),
    }
}

fn watch(dir: &std::path::Path, amount: i64, window: &str) {
    let path = dir.join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&path).unwrap();
    let text = match text.find("\n[tax_threshold]") {
        Some(i) => text[..i].to_owned() + "\n",
        None => text,
    };
    fs::write( // allow-direct-write
        path,
        format!("{text}\n[tax_threshold]\namount = {amount}\ncurrency = \"RSD\"\nwindow = \"{window}\"\nmonths = 12\n"),
    )
    .unwrap();
}

/// What each invoice is: see TAX-13.
fn invoices(dir: &std::path::Path) {
    let head = |number: &str, status: &str, currency: &str, supply: &str| {
        format!(
            "number = \"{number}\"\nstatus = \"{status}\"\ncurrency = \"{currency}\"\nissue_date = \"{supply}\"\nsupply_date = \"{supply}\"\n"
        )
    };
    // Counts 500.00; 200.00 of services abroad doesn't.
    put(
        dir,
        "a",
        "acme-studio",
        &(head("A-1", "sent", "RSD", "2026-06-01")
            + &line(50000, Some("rs-standard"))
            + &line(20000, Some("rs-services-abroad"))),
    );
    // The first day of the 12 months: counts 300.00, no code counts too.
    put(
        dir,
        "b",
        "acme-studio",
        &(head("A-2", "paid", "RSD", "2025-12-09") + &line(30000, None)),
    );
    // The day before: out.
    put(
        dir,
        "c",
        "acme-studio",
        &(head("A-3", "sent", "RSD", "2025-12-08") + &line(99999, None)),
    );
    // Draft, not sent, cancelled: out.
    put(
        dir,
        "d",
        "acme-studio",
        &(head("A-4", "draft", "RSD", "2026-06-01") + &line(99999, None)),
    );
    put(
        dir,
        "e",
        "acme-studio",
        &(head("A-5", "issued", "RSD", "2026-06-01") + &line(99999, None)),
    );
    put(
        dir,
        "f",
        "acme-studio",
        &(head("A-6", "cancelled", "RSD", "2026-06-01") + &line(99999, None)),
    );
    // In EUR: listed, not added.
    put(
        dir,
        "g",
        "acme-studio",
        &(head("A-7", "sent", "EUR", "2026-06-01")
            + &line(10000, Some("rs-standard"))
            + &line(5000, Some("rs-services-abroad"))),
    );
    // A credit note on A-1 takes 50.00 off.
    put(
        dir,
        "h",
        "acme-studio",
        &(head("A-8", "sent", "RSD", "2026-07-01")
            + "kind = \"credit_note\"\ncredits = \"A-1\"\n"
            + &line(5000, Some("rs-standard"))),
    );
    // Supplied after today: out.
    put(
        dir,
        "j",
        "acme-studio",
        &(head("A-9", "sent", "RSD", "2026-12-20") + &line(99999, None)),
    );
    // No date of supply: its issue date, 10.00 counted.
    put(
        dir,
        "k",
        "acme-studio",
        &("number = \"A-10\"\nstatus = \"sent\"\ncurrency = \"RSD\"\nissue_date = \"2026-03-01\"\n"
            .to_owned() + &line(1000, None)),
    );
    // A date of supply that isn't a date: the issue date, 1.00 counted.
    put(dir, "m", "acme-studio", &("number = \"A-11\"\nstatus = \"sent\"\ncurrency = \"RSD\"\nsupply_date = \"\"\nissue_date = \"2026-04-01\"\n".to_owned() + &line(100, None)));
    // A credit note in USD alone: nothing to list.
    put(
        dir,
        "n",
        "acme-studio",
        &(head("A-12", "sent", "USD", "2026-06-01")
            + "kind = \"credit_note\"\ncredits = \"X\"\n"
            + &line(700, None)),
    );
    // A credit note on A-7: 1.00 off the EUR, not another invoice.
    put(
        dir,
        "p",
        "acme-studio",
        &(head("A-14", "sent", "EUR", "2026-07-01")
            + "kind = \"credit_note\"\ncredits = \"A-7\"\n"
            + &line(100, Some("rs-standard"))),
    );
    // A code no longer in tax.toml counts: 2.00.
    put(
        dir,
        "o",
        "acme-studio",
        &(head("A-13", "sent", "RSD", "2026-05-01") + &line(200, Some("gone"))),
    );
    // Another company's: out.
    put(
        dir,
        "i",
        "other",
        &(head("O-1", "sent", "RSD", "2026-06-01") + &line(99999, None)),
    );
}

// scenario: TAX-13
#[test]
fn the_vat_limit_counts_what_counts_in_its_window() {
    let (dir, vault) = sample();
    invoices(dir.path());
    assert!(
        status(&vault, day("2026-12-08")).unwrap().is_empty(),
        "nothing watched"
    );

    watch(dir.path(), 90000, "rolling");
    let limits = status(&vault, day("2026-12-08")).unwrap();
    assert_eq!(limits.len(), 1);
    let l = &limits[0];
    assert_eq!(l.company, "acme-studio");
    assert_eq!(
        (l.from.as_str(), l.to.as_str()),
        ("2025-12-09", "2026-12-08")
    );
    assert_eq!(l.counted, 50000 + 30000 - 5000 + 1000 + 100 + 200);
    assert_eq!(l.amount, 90000);
    assert_eq!(l.currency, "RSD");
    assert_eq!(l.not_counted, 20000);
    assert_eq!(l.not_counted_invoices, 2, "A-1 in RSD and A-7 in EUR");
    assert_eq!(
        l.invoices, 5,
        "A-1, A-2, A-10, A-11, A-13; the credit note takes off"
    );
    assert_eq!(l.share_bp, 8477);
    assert_eq!(l.level, "near");
    assert_eq!(
        l.other_currencies,
        [OtherCurrency {
            currency: "EUR".into(),
            counted: 9900,
            invoices: 1
        }]
    );

    watch(dir.path(), 76300, "rolling");
    let l = &status(&vault, day("2026-12-08")).unwrap()[0];
    assert_eq!(
        (l.level.as_str(), l.share_bp),
        ("over", 10000),
        "at the limit is over"
    );
    watch(dir.path(), 95376, "rolling");
    assert_eq!(
        status(&vault, day("2026-12-08")).unwrap()[0].level,
        "ok",
        "79.99 %"
    );
    watch(dir.path(), 95375, "rolling");
    assert_eq!(
        status(&vault, day("2026-12-08")).unwrap()[0].level,
        "near",
        "80 %"
    );

    watch(dir.path(), 90000, "calendar-year");
    let l = &status(&vault, day("2026-12-08")).unwrap()[0];
    assert_eq!(l.from, "2026-01-01");
    assert_eq!(l.counted, 50000 - 5000 + 1000 + 100 + 200);
}

#[test]
fn a_rolling_window_starts_the_day_after_the_same_date_months_back() {
    assert_eq!(
        window_start("rolling", 12, day("2028-02-29")),
        day("2027-03-01")
    );
    assert_eq!(
        window_start("rolling", 1, day("2026-03-31")),
        day("2026-03-01")
    );
    assert_eq!(
        window_start("calendar-year", 12, day("2026-03-31")),
        day("2026-01-01")
    );
}
