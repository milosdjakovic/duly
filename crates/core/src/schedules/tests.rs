use std::fs;
use std::path::Path;

use super::*;
use crate::vault::FileVault;

const NOW: &str = "2026-09-30T10:00:00+02:00";

fn day(s: &str) -> NaiveDate {
    compute::date(s).unwrap()
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// v4-sample with a weekly schedule for Example Technologies, billed up to Friday 4 Sep 2026.
fn vault(extra: &str) -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/vaults/v4-sample"),
        dir.path(),
    );
    fs::create_dir_all(dir.path().join("schedules")).unwrap();
    let text = format!(
        "format_version = 4\nclient = \"example-tech\"\ncadence = \"weekly\"\nperiod_display = \"workweek\"\n\
         starts_on = \"2026-01-05\"\nlast_billed_until = \"2026-09-04\"\n{extra}\n\
         [[lines]]\nservice = \"software-development\"\n"
    );
    fs::write(dir.path().join("schedules/example-weekly.toml"), text).unwrap(); // allow-direct-write
    let v = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, v)
}

fn card(v: &Vault, today: &str) -> ScheduleCard {
    list(v, day(today))
        .unwrap()
        .into_iter()
        .find(|c| c.slug == "example-weekly")
        .unwrap()
}

fn drafts(v: &Vault, paths: &[String]) -> Vec<Invoice> {
    paths
        .iter()
        .map(|p| {
            v.load::<Invoice>(&VaultPath::new(p).unwrap())
                .unwrap()
                .unwrap()
        })
        .collect()
}

// scenario: SCHED-04
#[test]
fn sched_04_the_list_shows_the_weeks_not_billed_yet() {
    let (_d, v) = vault("");
    let cards = list(&v, day("2026-09-30")).unwrap();
    let c = cards.iter().find(|c| c.slug == "example-weekly").unwrap();
    let starts: Vec<_> = c.to_bill.iter().map(|p| p.start.as_str()).collect();
    assert_eq!(starts, ["2026-09-07", "2026-09-14", "2026-09-21"]);
    assert_eq!(c.to_bill[0].shown_end, "2026-09-11");
    assert_eq!(c.next.as_ref().unwrap().start, "2026-09-07");
    assert_eq!(c.client_name, "EXAMPLE TECHNOLOGIES LTD");
}

// scenario: SCHED-01
#[test]
fn sched_01_catch_up_drafts_are_dated_today_with_their_week_as_supply() {
    let (dir, v) = vault("");
    let starts: Vec<String> = ["2026-09-21", "2026-09-07", "2026-09-14"]
        .map(String::from)
        .into();
    let made = generate(
        &v,
        "example-weekly",
        &starts,
        &Default::default(),
        NOW,
        day("2026-09-30"),
    )
    .unwrap();
    let inv = drafts(&v, &made);
    assert_eq!(inv.len(), 3);
    for (i, (start, end)) in [
        ("2026-09-07", "2026-09-11"),
        ("2026-09-14", "2026-09-18"),
        ("2026-09-21", "2026-09-25"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = &inv[i];
        // Not backdated: a draft is dated when it's sent.
        assert_eq!(x.issue_date, None);
        assert_eq!(
            x.period
                .as_ref()
                .map(|p| (p.start.as_str(), p.end.as_str())),
            Some((start, end))
        );
        assert_eq!(x.schedule.as_deref(), Some("example-weekly"));
        assert_eq!(x.lines.len(), 1);
        // The client's own price, and the week in the line's text as the vault shows dates.
        assert_eq!(x.lines[0].amount, 25000);
        assert!(
            x.lines[0]
                .description
                .contains("Software Development Services ("),
            "{}",
            x.lines[0].description
        );
        assert_eq!(
            x.lines[0].period.as_ref().map(|p| p.start.as_str()),
            Some(start)
        );
    }
    let s = fs::read_to_string(dir.path().join("schedules/example-weekly.toml")).unwrap();
    assert!(s.contains("last_billed_until = \"2026-09-27\""), "{s}");
    // The list tells the drafts apart by their weeks, in order.
    let cards = invoices::list(&v, day("2026-09-30")).unwrap();
    let weeks: Vec<_> = cards
        .iter()
        .filter(|c| c.status == "draft")
        .filter_map(|c| c.period_start.as_deref().zip(c.period_end.as_deref()))
        .collect();
    assert_eq!(
        weeks,
        [
            ("2026-09-07", "2026-09-11"),
            ("2026-09-14", "2026-09-18"),
            ("2026-09-21", "2026-09-25")
        ]
    );
    // Billed weeks are no longer to bill.
    assert!(card(&v, "2026-09-30").to_bill.is_empty());
}

// scenario: SCHED-05
#[test]
fn sched_05_combined_weeks_make_one_invoice_with_a_line_each() {
    let (_d, v) = vault("combine = true");
    let starts: Vec<String> = ["2026-09-07", "2026-09-14"].map(String::from).into();
    let made = generate(
        &v,
        "example-weekly",
        &starts,
        &Default::default(),
        NOW,
        day("2026-09-30"),
    )
    .unwrap();
    let inv = drafts(&v, &made);
    assert_eq!(inv.len(), 1);
    assert_eq!(inv[0].lines.len(), 2);
    let p = inv[0].period.as_ref().unwrap();
    assert_eq!(
        (p.start.as_str(), p.end.as_str()),
        ("2026-09-07", "2026-09-18")
    );
}

// scenario: SCHED-06
#[test]
fn sched_06_a_range_is_every_week_starting_in_it() {
    let (_d, v) = vault("");
    let weeks = between(&v, "example-weekly", "2026-06-01", "2026-06-30").unwrap();
    assert_eq!(weeks.len(), 5);
    assert_eq!(weeks[4].start, "2026-06-29");
    // Billing an old range leaves the last billed day where it was.
    let starts: Vec<String> = weeks.iter().map(|w| w.start.clone()).collect();
    generate(
        &v,
        "example-weekly",
        &starts,
        &Default::default(),
        NOW,
        day("2026-09-30"),
    )
    .unwrap();
    assert_eq!(
        load(&v, "example-weekly")
            .unwrap()
            .schedule
            .last_billed_until
            .as_deref(),
        Some("2026-09-04")
    );
}

// scenario: SCHED-07
#[test]
fn sched_07_a_template_without_periods_makes_a_draft_now() {
    let (dir, v) = vault("");
    let p = dir.path().join("schedules/example-weekly.toml");
    let text = fs::read_to_string(&p)
        .unwrap()
        .replace("cadence = \"weekly\"", "cadence = \"none\"");
    fs::write(&p, text).unwrap(); // allow-direct-write
    let made = generate(
        &v,
        "example-weekly",
        &[],
        &Default::default(),
        NOW,
        day("2026-09-30"),
    )
    .unwrap();
    let inv = drafts(&v, &made);
    assert_eq!(inv.len(), 1);
    assert!(inv[0].period.is_none());
    assert_eq!(inv[0].lines[0].amount, 25000);
    assert!(card(&v, "2026-09-30").to_bill.is_empty());
}

#[test]
fn a_day_no_period_starts_on_is_refused() {
    let (_d, v) = vault("");
    let err = generate(
        &v,
        "example-weekly",
        &["2026-09-08".to_owned()],
        &Default::default(),
        NOW,
        day("2026-09-30"),
    )
    .unwrap_err();
    assert!(err.to_string().contains("No period"), "{err}");
}

#[test]
fn save_keeps_keys_it_does_not_know_and_refuses_a_stale_revision() {
    let (dir, v) = vault("mode = \"draft\"");
    let f = load(&v, "example-weekly").unwrap();
    let mut s = f.schedule.clone();
    s.combine = true;
    assert!(matches!(
        save(&v, "example-weekly", s.clone(), &f.revision).unwrap(),
        ScheduleSave::Saved { .. }
    ));
    let text = fs::read_to_string(dir.path().join("schedules/example-weekly.toml")).unwrap();
    assert!(
        text.contains("mode = \"draft\"") && text.contains("combine = true"),
        "{text}"
    );
    assert_eq!(
        save(&v, "example-weekly", s, &f.revision).unwrap(),
        ScheduleSave::ChangedOnDisk
    );
}

#[test]
fn a_line_text_of_my_own_gets_the_week_filled_in() {
    let (dir, v) = vault("");
    let p = dir.path().join("schedules/example-weekly.toml");
    let text = fs::read_to_string(&p).unwrap()
        + "description = \"Work {{period.start}} to {{period.end}}\"\n";
    fs::write(&p, text).unwrap(); // allow-direct-write
    let made = generate(
        &v,
        "example-weekly",
        &["2026-09-07".to_owned()],
        &Default::default(),
        NOW,
        day("2026-09-30"),
    )
    .unwrap();
    let d = &drafts(&v, &made)[0].lines[0].description;
    assert!(
        d.starts_with("Work ") && !d.contains("{{") && d.contains("2026") && d.contains("11"),
        "{d}"
    );
}

#[test]
fn drafts_list_in_the_order_of_their_weeks_whatever_order_they_were_made_in() {
    let (_d, v) = vault("");
    for start in ["2026-09-14", "2026-09-21", "2026-09-07"] {
        generate(
            &v,
            "example-weekly",
            &[start.to_owned()],
            &Default::default(),
            NOW,
            day("2026-09-30"),
        )
        .unwrap();
    }
    let starts: Vec<_> = invoices::list(&v, day("2026-09-30"))
        .unwrap()
        .into_iter()
        .filter(|c| c.status == "draft")
        .filter_map(|c| c.period_start)
        .collect();
    assert_eq!(starts, ["2026-09-07", "2026-09-14", "2026-09-21"]);
}

#[test]
fn a_month_always_shows_whole_even_if_the_file_says_workweek() {
    let (dir, v) = vault("");
    let p = dir.path().join("schedules/example-weekly.toml");
    let text = fs::read_to_string(&p)
        .unwrap()
        .replace("cadence = \"weekly\"", "cadence = \"monthly\"")
        .replace("starts_on = \"2026-01-05\"", "starts_on = \"2026-02-01\"")
        .replace("last_billed_until = \"2026-09-04\"\n", "");
    fs::write(&p, text).unwrap(); // allow-direct-write
    let card = &card(&v, "2026-03-02");
    assert_eq!(
        (
            card.to_bill[0].shown_start.as_str(),
            card.to_bill[0].shown_end.as_str()
        ),
        ("2026-02-01", "2026-02-28")
    );
    let made = generate(
        &v,
        "example-weekly",
        &["2026-02-01".to_owned()],
        &Default::default(),
        NOW,
        day("2026-03-02"),
    )
    .unwrap();
    let per = drafts(&v, &made)[0].period.clone().unwrap();
    assert_eq!(
        (per.start.as_str(), per.end.as_str()),
        ("2026-02-01", "2026-02-28")
    );
}

// scenario: SCHED-12
#[test]
fn sched_12_a_quantity_to_ask_is_entered_per_period_or_left_for_the_draft() {
    let (dir, v) = vault("");
    let path = dir.path().join("schedules/example-weekly.toml");
    let text = fs::read_to_string(&path).unwrap()
        + "quantity = \"ask\"\n[[lines]]\ndescription = \"Hosting\"\nrate = 500\n";
    fs::write(&path, text).unwrap(); // allow-direct-write
    let c = card(&v, "2026-09-30");
    assert_eq!(c.asks, ["Software Development Services"]);

    let starts: Vec<String> = ["2026-09-07", "2026-09-14"].map(String::from).into();
    let quantities = [("2026-09-07".to_owned(), vec![Some(3.0)])].into();
    let made = generate(
        &v,
        "example-weekly",
        &starts,
        &quantities,
        NOW,
        day("2026-09-30"),
    )
    .unwrap();
    let inv = drafts(&v, &made);
    assert_eq!(
        (inv[0].lines[0].quantity, inv[0].lines[0].amount),
        (Some(3.0), 75000)
    );
    // Not entered: the draft has the line without a quantity, to fill in before sending.
    assert_eq!(
        (inv[1].lines[0].quantity, inv[1].lines[0].amount),
        (None, 0)
    );
    assert_eq!(inv[1].lines[0].rate, Some(25000));
    // A line with a price and no quantity is one of it.
    assert_eq!(
        (inv[1].lines[1].quantity, inv[1].lines[1].amount),
        (Some(1.0), 500)
    );
    // The file keeps "ask".
    let back = load(&v, "example-weekly").unwrap();
    assert_eq!(back.schedule.lines[0].quantity, Some(ScheduleQuantity::ASK));
}

#[test]
fn a_quantity_that_is_neither_a_number_nor_ask_is_refused() {
    let (_d, v) = vault("");
    let mut s = load(&v, "example-weekly").unwrap();
    s.schedule.lines[0].quantity = Some(ScheduleQuantity::Number(2.0));
    assert!(save(&v, "example-weekly", s.schedule.clone(), &s.revision).is_ok());
    let text: std::result::Result<crate::model::ScheduleLine, _> =
        toml::from_str("quantity = \"many\"");
    assert!(text.is_err(), "only a number or \"ask\"");
}
