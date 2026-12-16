use std::fs;

use super::*;
use crate::testing::{day, sample};

const TODAY: &str = "2026-12-14";

/// A sent invoice written as the app keeps one: `lines` are (amount in cents, tax code).
#[allow(clippy::too_many_arguments)]
fn invoice(
    dir: &std::path::Path,
    number: &str,
    kind: &str,
    company: &str,
    client: &str,
    currency: &str,
    issued: &str,
    due: &str,
    lines: &[(i64, &str)],
    payments: &[(&str, i64)],
) {
    let slug = number.to_lowercase().replace('/', "-");
    let name = |slug: &str, real: &str| {
        if slug == real.split(' ').next().unwrap_or_default() {
            real.split_once(' ')
                .map_or(String::new(), |(_, n)| n.to_owned())
        } else {
            format!("{slug} name")
        }
    };
    let from = name(company, "acme-studio ACME STUDIO DOO");
    let to = name(client, "example-tech EXAMPLE TECHNOLOGIES LTD");
    let mut t = format!(
        "format_version = 5\nnumber = \"{number}\"\nkind = \"{kind}\"\nstatus = \"sent\"\nidentity = \"{company}\"\nclient = \"{client}\"\ncurrency = \"{currency}\"\nissue_date = \"{issued}\"\nsupply_date = \"{issued}\"\ndue_date = \"{due}\"\n\n[snapshot.from]\nname = \"{from}\"\n\n[snapshot.to]\nname = \"{to}\"\n"
    );
    for (amount, code) in lines.iter().filter(|l| l.1.is_empty()) {
        t += &format!("\n[[lines]]\ndescription = \"Work\"\namount = {amount}\n");
    }
    for (amount, code) in lines.iter().filter(|l| !l.1.is_empty()) {
        let (category, rate) = match *code {
            "rs-standard" => ("S", 2000),
            _ => ("O", 0),
        };
        t += &format!(
            "\n[[lines]]\ndescription = \"Work\"\namount = {amount}\ntax = {{ code = \"{code}\", category = \"{category}\", rate_bp = {rate} }}\n"
        );
    }
    // What sending stores: the totals and the tax per category and rate.
    let mut groups: Vec<(&str, u32, i64)> = Vec::new();
    for (amount, code) in lines.iter().filter(|l| !l.1.is_empty()) {
        let (category, rate) = if *code == "rs-standard" {
            ("S", 2000)
        } else {
            ("O", 0)
        };
        match groups.iter_mut().find(|g| g.0 == category) {
            Some(g) => g.2 += amount,
            None => groups.push((category, rate, *amount)),
        }
    }
    let mut tax = 0;
    for (category, rate, base) in &groups {
        let on = base * i64::from(*rate) / 10000;
        tax += on;
        t += &format!(
            "\n[[tax_summary]]\ncategory = \"{category}\"\nrate_bp = {rate}\nbase = {base}\ntax = {on}\n"
        );
    }
    let subtotal: i64 = lines.iter().map(|l| l.0).sum();
    t += &format!(
        "\n[totals]\nsubtotal = {subtotal}\ntax = {tax}\ntotal = {}\n",
        subtotal + tax
    );
    for (on, amount) in payments {
        t += &format!("\n[[payments]]\ndate = \"{on}\"\namount = {amount}\n");
    }
    let folder = dir.join(format!("invoices/{company}/2026"));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{slug}.toml")), t).unwrap(); // allow-direct-write
}

fn year() -> ReportFilter {
    ReportFilter {
        from: "2026-01-01".into(),
        to: "2026-12-31".into(),
        ..Default::default()
    }
}

fn month<'a>(r: &'a Income, label: &str, currency: &str) -> &'a IncomeRow {
    r.by_month
        .iter()
        .find(|m| m.label == label && m.currency == currency)
        .unwrap_or_else(|| panic!("no {label} {currency}: {:?}", r.by_month))
}

// scenario: REPORT-01
#[test]
fn income_per_month_counts_what_was_billed_and_what_was_received() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-03-10",
        "2026-03-31",
        &[(100000, "rs-services-abroad")],
        &[("2026-04-02", 40000), ("2026-05-05", 60000)],
    );
    let r = income(&vault, &year(), day(TODAY)).unwrap();
    assert_eq!(r.by_month.len(), 12, "every month of the period");
    assert_eq!(r.by_month[0].label, "Jan 2026");
    let mar = month(&r, "Mar 2026", "EUR");
    assert_eq!((mar.billed, mar.received, mar.invoices), (100000, 0, 1));
    assert_eq!(month(&r, "Apr 2026", "EUR").received, 40000);
    assert_eq!(month(&r, "May 2026", "EUR").received, 60000);
    assert_eq!(month(&r, "Apr 2026", "EUR").billed, 0);
    assert_eq!(r.totals.len(), 1);
    assert_eq!((r.totals[0].billed, r.totals[0].received), (100000, 100000));
    assert_eq!(r.by_client.len(), 1);
    assert_eq!(r.by_client[0].label, "EXAMPLE TECHNOLOGIES LTD");

    // A period from mid-April: the months cut to it, the March invoice and April payment out.
    let spring = ReportFilter {
        from: "2026-04-15".into(),
        to: "2026-05-31".into(),
        ..Default::default()
    };
    let r = income(&vault, &spring, day(TODAY)).unwrap();
    let labels: Vec<&str> = r.by_month.iter().map(|m| m.label.as_str()).collect();
    assert_eq!(labels, ["Apr 2026", "May 2026"]);
    assert_eq!((r.totals[0].billed, r.totals[0].received), (0, 60000));
}

// scenario: REPORT-02
#[test]
fn a_credit_note_takes_off_in_its_own_month() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-03-10",
        "2026-03-31",
        &[(100000, "rs-services-abroad")],
        &[],
    );
    invoice(
        d,
        "AS-2/2026",
        "credit_note",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-04-08",
        "2026-04-08",
        &[(20000, "rs-services-abroad")],
        &[],
    );
    let r = income(&vault, &year(), day(TODAY)).unwrap();
    assert_eq!(month(&r, "Mar 2026", "EUR").billed, 100000);
    let apr = month(&r, "Apr 2026", "EUR");
    assert_eq!(
        (apr.billed, apr.invoices),
        (-20000, 0),
        "a credit note isn't an invoice billed"
    );
    assert_eq!(r.totals[0].billed, 80000);
    assert_eq!(r.totals[0].invoices, 1);
}

// scenario: REPORT-03
#[test]
fn each_currency_has_its_own_total() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-03-10",
        "2026-03-31",
        &[(100000, "rs-services-abroad")],
        &[],
    );
    invoice(
        d,
        "AS-2/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "RSD",
        "2026-03-12",
        "2026-03-31",
        &[(5000000, "rs-standard")],
        &[],
    );
    let r = income(&vault, &year(), day(TODAY)).unwrap();
    assert_eq!(month(&r, "Mar 2026", "EUR").billed, 100000);
    assert_eq!(
        month(&r, "Mar 2026", "RSD").billed,
        6000000,
        "with its tax, as billed"
    );
    assert_eq!(r.by_month.len(), 24, "twelve months for each currency");
    let currencies: Vec<&str> = r.totals.iter().map(|t| t.currency.as_str()).collect();
    assert_eq!(currencies, ["EUR", "RSD"]);
}

// scenario: REPORT-04
#[test]
fn income_agrees_with_the_overview() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-03-10",
        "2026-03-31",
        &[(100000, "rs-services-abroad")],
        &[("2026-04-02", 40000)],
    );
    invoice(
        d,
        "AS-2/2026",
        "credit_note",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-04-08",
        "2026-04-08",
        &[(20000, "rs-services-abroad")],
        &[],
    );
    invoice(
        d,
        "AS-3/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "RSD",
        "2026-11-12",
        "2026-11-30",
        &[(5000000, "rs-standard")],
        &[("2026-12-01", 6000000)],
    );
    // Paid last year's invoice this year: received this year.
    invoice(
        d,
        "AS-9/2025",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2025-12-20",
        "2026-01-10",
        &[(30000, "rs-services-abroad")],
        &[("2026-01-05", 30000)],
    );
    let overview = crate::dashboard::build(&vault, day(TODAY)).unwrap();
    let r = income(&vault, &year(), day(TODAY)).unwrap();
    assert!(!overview.totals.is_empty());
    for t in &overview.totals {
        let rows: Vec<&IncomeRow> = r
            .by_month
            .iter()
            .filter(|m| m.currency == t.currency)
            .collect();
        let billed: Vec<i64> = rows.iter().map(|m| m.billed).collect();
        let received: Vec<i64> = rows.iter().map(|m| m.received).collect();
        assert_eq!(billed, t.billed_by_month, "{} billed", t.currency);
        assert_eq!(received, t.received_by_month, "{} received", t.currency);
    }
}

// scenario: REPORT-05
#[test]
fn unpaid_invoices_by_how_late_they_are() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-11-01",
        "2026-12-04",
        &[(10000, "rs-services-abroad")],
        &[],
    ); // 10 days late
    invoice(
        d,
        "AS-2/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-10-01",
        "2026-10-30",
        &[(20000, "rs-services-abroad")],
        &[],
    ); // 45 days late
    invoice(
        d,
        "AS-3/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-12-10",
        "2026-12-19",
        &[(40000, "rs-services-abroad")],
        &[],
    ); // due in 5 days
    invoice(
        d,
        "AS-4/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-12-01",
        "2026-12-14",
        &[(80000, "rs-services-abroad")],
        &[("2026-12-05", 30000)],
    ); // due today, part paid
    invoice(
        d,
        "AS-5/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-06-01",
        "2026-06-15",
        &[(99900, "rs-services-abroad")],
        &[("2026-06-10", 99900)],
    ); // paid
    let r = unpaid(&vault, &year(), day(TODAY)).unwrap();
    assert_eq!(r.as_of, TODAY);
    assert_eq!(r.groups.len(), 5);
    assert_eq!(r.rows.len(), 1);
    let row = &r.rows[0];
    assert_eq!(row.client.as_deref(), Some("example-tech"));
    assert_eq!(
        row.groups,
        [40000 + 50000, 10000, 20000, 0, 0],
        "due today isn't late"
    );
    assert_eq!((row.owed, row.invoices), (120000, 4));
    assert_eq!(r.totals[0].owed, 120000);
    // The period doesn't narrow what is owed.
    let march = ReportFilter {
        from: "2026-03-01".into(),
        to: "2026-03-31".into(),
        ..Default::default()
    };
    assert_eq!(
        unpaid(&vault, &march, day(TODAY)).unwrap().totals[0].owed,
        120000
    );
}

#[test]
fn the_age_groups_start_the_day_after_the_due_date() {
    let got: Vec<usize> = [-5, 0, 1, 30, 31, 60, 61, 90, 91]
        .iter()
        .map(|d| age_group(*d))
        .collect();
    assert_eq!(got, [0, 0, 1, 1, 2, 2, 3, 3, 4]);
}

// scenario: REPORT-06
#[test]
fn tax_per_rate_by_date_of_supply() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "RSD",
        "2026-10-10",
        "2026-10-31",
        &[(100000, "rs-standard"), (50000, "rs-not-vat-registered")],
        &[],
    );
    invoice(
        d,
        "AS-2/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "RSD",
        "2026-11-10",
        "2026-11-30",
        &[(200000, "rs-standard")],
        &[],
    );
    invoice(
        d,
        "AS-3/2026",
        "credit_note",
        "acme-studio",
        "example-tech",
        "RSD",
        "2026-11-20",
        "2026-11-20",
        &[(10000, "rs-standard")],
        &[],
    );
    invoice(
        d,
        "AS-4/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "RSD",
        "2026-09-10",
        "2026-09-30",
        &[(70000, "rs-standard")],
        &[],
    ); // before the period
    let q4 = ReportFilter {
        from: "2026-10-01".into(),
        to: "2026-12-31".into(),
        ..Default::default()
    };
    let r = tax(&vault, &q4, day(TODAY)).unwrap();
    let s = r.rows.iter().find(|x| x.category == "S").unwrap();
    assert_eq!(
        (s.rate_bp, s.invoices, s.base, s.tax),
        (2000, 2, 290000, 58000)
    );
    assert_eq!(s.codes, ["Serbian VAT 20 %"]);
    assert_eq!(s.company, "acme-studio");
    let o = r.rows.iter().find(|x| x.category == "O").unwrap();
    assert_eq!(
        (o.base, o.tax, o.invoices),
        (50000, 0, 1),
        "a code with no tax shows too"
    );
    assert_eq!(o.codes, ["Not in the VAT system"]);
    assert_eq!(r.rows.len(), 2);
}

// scenario: REPORT-07
#[test]
fn filters_narrow_every_report() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-10-10",
        "2026-10-31",
        &[(100000, "rs-standard")],
        &[],
    );
    invoice(
        d,
        "AS-2/2026",
        "invoice",
        "acme-studio",
        "other-client",
        "EUR",
        "2026-10-12",
        "2026-10-31",
        &[(200000, "rs-standard")],
        &[],
    );
    invoice(
        d,
        "OC-1/2026",
        "invoice",
        "other-company",
        "example-tech",
        "EUR",
        "2026-10-14",
        "2026-10-31",
        &[(400000, "rs-standard")],
        &[],
    );
    invoice(
        d,
        "AS-3/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-06-14",
        "2026-06-30",
        &[(800000, "rs-standard")],
        &[],
    );
    let one = ReportFilter {
        from: "2026-10-01".into(),
        to: "2026-12-31".into(),
        company: Some("acme-studio".into()),
        client: Some("example-tech".into()),
    };
    let i = income(&vault, &one, day(TODAY)).unwrap();
    assert_eq!(i.totals[0].billed, 120000);
    let u = unpaid(&vault, &one, day(TODAY)).unwrap();
    assert_eq!(u.totals[0].owed, 120000 + 960000, "unpaid: any period");
    let t = tax(&vault, &one, day(TODAY)).unwrap();
    assert_eq!((t.rows.len(), t.rows[0].base), (1, 100000));
    // Nothing picked: all of them.
    let all = ReportFilter {
        company: Some(String::new()),
        ..year()
    };
    assert_eq!(
        income(&vault, &all, day(TODAY)).unwrap().totals[0].billed,
        120000 + 240000 + 480000 + 960000
    );
}

#[test]
fn a_period_that_ends_before_it_starts_is_refused() {
    let (_dir, vault) = sample();
    let f = ReportFilter {
        from: "2026-12-01".into(),
        to: "2026-11-01".into(),
        ..Default::default()
    };
    let e = income(&vault, &f, day(TODAY)).unwrap_err().to_string();
    assert!(e.contains("ends before it starts"), "{e}");
    let f = ReportFilter {
        from: "soon".into(),
        ..f
    };
    assert!(
        tax(&vault, &f, day(TODAY))
            .unwrap_err()
            .to_string()
            .contains("isn't a date")
    );
}

#[test]
fn the_named_periods_are_worked_out_from_today() {
    let p = periods(day("2026-02-14"));
    let got: Vec<(&str, &str, &str)> = p
        .iter()
        .map(|p| (p.id.as_str(), p.from.as_str(), p.to.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("this-month", "2026-02-01", "2026-02-28"),
            ("last-month", "2026-01-01", "2026-01-31"),
            ("this-quarter", "2026-01-01", "2026-03-31"),
            ("last-quarter", "2025-10-01", "2025-12-31"),
            ("this-year", "2026-01-01", "2026-12-31"),
            ("last-year", "2025-01-01", "2025-12-31"),
        ]
    );
}

// scenario: REPORT-08
#[test]
fn a_report_saves_as_csv_with_the_numbers_on_screen() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-03-10",
        "2026-03-31",
        &[(100000, "rs-standard")],
        &[("2026-04-02", 40000)],
    );
    let text = csv(&vault, ReportKind::Income, &year(), day(TODAY)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "section,label,currency,billed,received,invoices");
    assert!(
        lines.contains(&"month,Mar 2026,EUR,1200.00,0.00,1"),
        "{text}"
    );
    assert!(
        lines.contains(&"month,Apr 2026,EUR,0.00,400.00,0"),
        "{text}"
    );
    assert!(
        lines.contains(&"client,EXAMPLE TECHNOLOGIES LTD,EUR,1200.00,400.00,1"),
        "{text}"
    );
    assert!(
        lines.contains(&"total,Total,EUR,1200.00,400.00,1"),
        "{text}"
    );
    assert_eq!(lines.len(), 1 + 12 + 1 + 1);

    let text = csv(&vault, ReportKind::Unpaid, &year(), day(TODAY)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        "client,currency,Not due yet,1 to 30 days,31 to 60 days,61 to 90 days,More than 90 days,owed,invoices"
    );
    assert_eq!(
        lines[1],
        "EXAMPLE TECHNOLOGIES LTD,EUR,0.00,0.00,0.00,0.00,800.00,800.00,1"
    );

    let text = csv(&vault, ReportKind::Tax, &year(), day(TODAY)).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        "company,currency,category,rate,codes,invoices,base,tax"
    );
    assert_eq!(
        lines[1],
        "ACME STUDIO DOO,EUR,S,20.00,Serbian VAT 20 %,1,1000.00,200.00"
    );
}

#[test]
fn lines_with_no_tax_code_count_in_tax_as_no_tax_code_and_a_code_gone_from_the_list_by_its_id() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-02-10",
        "2026-02-28",
        &[(50000, ""), (10000, "rs-standard")],
        &[],
    );
    invoice(
        d,
        "AS-2/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-02-12",
        "2026-02-28",
        &[(7000, "old-code")],
        &[],
    );
    let r = tax(&vault, &year(), day(TODAY)).unwrap();
    let none = r
        .rows
        .iter()
        .find(|x| x.category.is_empty())
        .expect("a row for no tax code");
    assert_eq!((none.base, none.tax, none.invoices), (50000, 0, 1));
    assert!(none.codes.is_empty());
    let gone = r
        .rows
        .iter()
        .find(|x| x.codes == ["old-code"])
        .expect("the old code by its id");
    assert_eq!(gone.base, 7000);
    let text = csv(&vault, ReportKind::Tax, &year(), day(TODAY)).unwrap();
    assert!(
        text.lines()
            .any(|l| l.starts_with("ACME STUDIO DOO,EUR,,0.00,No tax code,1,500.00,0.00")),
        "{text}"
    );
    // Before tax adds up to what was billed before tax.
    assert_eq!(r.rows.iter().map(|x| x.base).sum::<i64>(), 67000);
}

#[test]
fn an_invoice_with_no_due_date_is_not_due_yet() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "example-tech",
        "EUR",
        "2026-01-10",
        "2026-01-31",
        &[(10000, "rs-services-abroad")],
        &[],
    );
    let path = d.join("invoices/acme-studio/2026/as-1-2026.toml");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("due_date = \"2026-01-31\"\n", "");
    fs::write(&path, text).unwrap(); // allow-direct-write
    let r = unpaid(&vault, &year(), day(TODAY)).unwrap();
    assert_eq!(r.rows[0].groups, [10000, 0, 0, 0, 0]);
}

#[test]
fn two_clients_with_the_same_name_stay_apart() {
    let (dir, vault) = sample();
    let d = dir.path();
    invoice(
        d,
        "AS-1/2026",
        "invoice",
        "acme-studio",
        "twin-a",
        "EUR",
        "2026-03-10",
        "2026-03-31",
        &[(10000, "rs-services-abroad")],
        &[],
    );
    invoice(
        d,
        "AS-2/2026",
        "invoice",
        "acme-studio",
        "twin-b",
        "EUR",
        "2026-03-12",
        "2026-03-31",
        &[(20000, "rs-services-abroad")],
        &[],
    );
    for slug in ["twin-a", "twin-b"] {
        let p = d.join(format!(
            "invoices/acme-studio/2026/as-{}-2026.toml",
            if slug == "twin-a" { 1 } else { 2 }
        ));
        let text = fs::read_to_string(&p)
            .unwrap()
            .replace(&format!("{slug} name"), "Twin Ltd");
        fs::write(&p, text).unwrap(); // allow-direct-write
    }
    let i = income(&vault, &year(), day(TODAY)).unwrap();
    assert_eq!(i.by_client.len(), 2, "{:?}", i.by_client);
    assert!(i.by_client.iter().all(|c| c.label == "Twin Ltd"));
    let u = unpaid(&vault, &year(), day(TODAY)).unwrap();
    let slugs: Vec<_> = u.rows.iter().map(|r| r.client.clone().unwrap()).collect();
    assert_eq!(slugs.len(), 2);
    assert!(slugs.contains(&"twin-a".to_owned()) && slugs.contains(&"twin-b".to_owned()));
}
