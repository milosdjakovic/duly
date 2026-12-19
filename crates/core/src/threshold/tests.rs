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

/// A v3 company's one limit: migrated to v4, it must count what it counted (TAX-15).
fn watch(dir: &std::path::Path, amount: i64, window: &str) {
    let path = dir.join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("format_version = 8", "format_version = 3");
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

/// Sets the company's limits in the current format (a v3 `[tax_threshold]` is what `watch` writes).
fn limits(dir: &std::path::Path, toml: &str) {
    let path = dir.join("identities/acme-studio/identity.toml");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("format_version = 3", "format_version = 8");
    let text = match text.find("\n[tax_threshold]") {
        Some(i) => text[..i].to_owned() + "\n",
        None => text,
    };
    fs::write(path, format!("{text}\n{toml}")).unwrap(); // allow-direct-write
}

fn paid(date: &str, amount: i64, received: Option<i64>) -> String {
    match received {
        Some(r) => format!(
            "\n[[payments]]\ndate = \"{date}\"\namount = {amount}\nreceived = {r}\nreceived_currency = \"RSD\"\n"
        ),
        None => format!("\n[[payments]]\ndate = \"{date}\"\namount = {amount}\n"),
    }
}

/// Payments for TAX-16: the window runs 2025-12-09 to 2026-12-08.
fn payments(dir: &std::path::Path) {
    let head = |number: &str, currency: &str, issued: &str| {
        format!(
            "number = \"{number}\"\nstatus = \"paid\"\ncurrency = \"{currency}\"\nissue_date = \"{issued}\"\n"
        )
    };
    // Half of it counts (the other half is services abroad): 500.00 of 1,000.00 paid.
    put(
        dir,
        "p1",
        "acme-studio",
        &(head("P-1", "RSD", "2026-02-20")
            + &line(50000, Some("rs-standard"))
            + &line(50000, Some("rs-services-abroad"))
            + &paid("2026-03-01", 100000, None)),
    );
    // Paid in EUR, 11,700.00 RSD arrived: that counts.
    put(
        dir,
        "p2",
        "acme-studio",
        &(head("P-2", "EUR", "2026-04-20")
            + &line(10000, Some("rs-standard"))
            + &paid("2026-05-01", 10000, Some(1170000))),
    );
    // Paid in EUR, what arrived not typed: listed, not added.
    put(
        dir,
        "p3",
        "acme-studio",
        &(head("P-3", "EUR", "2026-05-20")
            + &line(20000, Some("rs-standard"))
            + &paid("2026-06-01", 20000, None)),
    );
    // Issued long before the window; one payment the day before it (out), one on its first day.
    put(
        dir,
        "p4",
        "acme-studio",
        &(head("P-4", "RSD", "2024-01-10")
            + &line(30000, None)
            + &paid("2025-12-08", 29000, None)
            + &paid("2025-12-09", 1000, None)),
    );
    // A credit note: what arrived doesn't change.
    put(
        dir,
        "p5",
        "acme-studio",
        &(head("P-5", "RSD", "2026-07-01")
            + "kind = \"credit_note\"\ncredits = \"P-1\"\n"
            + &line(5000, Some("rs-standard"))),
    );
    // A draft with a payment typed in: not sent, out.
    put(
        dir,
        "p6",
        "acme-studio",
        &("status = \"draft\"\ncurrency = \"RSD\"\n".to_owned()
            + &line(9999, None)
            + &paid("2026-06-01", 9999, None)),
    );
}

// scenario: TAX-16
#[test]
fn a_paid_limit_counts_what_arrived_in_its_window() {
    let (dir, vault) = sample();
    payments(dir.path());
    limits(
        dir.path(),
        "[[tax_thresholds]]\namount = 2000000\ncurrency = \"RSD\"\nwindow = \"rolling\"\nmonths = 12\nbasis = \"paid\"\n",
    );
    let all = status(&vault, day("2026-12-08")).unwrap();
    assert_eq!(all.len(), 1);
    let l = &all[0];
    assert_eq!(l.basis, "paid");
    assert_eq!(
        (l.from.as_str(), l.to.as_str()),
        ("2025-12-09", "2026-12-08")
    );
    assert_eq!(l.counted, 50000 + 1170000 + 1000);
    assert_eq!(l.invoices, 3, "P-1, P-2, P-4");
    assert_eq!(
        l.missing,
        [Missing {
            number: "P-3".into(),
            path: "invoices/acme-studio/2026/p3.toml".into(),
            date: "2026-06-01".into(),
            amount: 20000,
            currency: "EUR".into()
        }]
    );
    assert_eq!(l.share_bp, 6105);
}

// scenario: TAX-17
#[test]
fn a_company_can_watch_last_year_and_this_year_together() {
    let (dir, vault) = sample();
    invoices(dir.path());
    limits(
        dir.path(),
        "[[tax_thresholds]]\nlabel = \"Last year\"\namount = 200000\ncurrency = \"RSD\"\nwindow = \"previous-year\"\nbasis = \"supplied\"\n\n[[tax_thresholds]]\nlabel = \"This year\"\namount = 50000\ncurrency = \"RSD\"\nwindow = \"calendar-year\"\nbasis = \"supplied\"\n",
    );
    let all = status(&vault, day("2026-12-08")).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].label.as_deref(), Some("Last year"));
    assert_eq!(
        (all[0].from.as_str(), all[0].to.as_str()),
        ("2025-01-01", "2025-12-31")
    );
    assert_eq!(all[0].counted, 30000 + 99999);
    assert_eq!(all[1].label.as_deref(), Some("This year"));
    assert_eq!(all[1].counted, 50000 - 5000 + 1000 + 100 + 200);
    assert_eq!(all[1].level, "near");
}
