use std::fs;

use chrono::NaiveDateTime;

use super::*;
use crate::invoices::{self, IssueResult};
use crate::pdf::tests::{NOW, day, draft, sample};
use crate::vault::Vault;

/// A new draft sent on `on`, due 21 days later.
fn sent_on(vault: &Vault, on: &str) {
    let d = draft(vault);
    let r = invoices::send(vault, &d.path, &d.revision, None, NOW, day(on), &|_| {
        Ok(None)
    })
    .unwrap();
    assert!(matches!(r, IssueResult::Issued { .. }), "{r:?}");
}

// scenario: NOTIFY-01
#[test]
fn the_days_summary_says_what_is_due() {
    let (dir, vault) = sample();
    sent_on(&vault, "2026-09-14"); // due 5 October: late
    sent_on(&vault, "2026-09-15");
    sent_on(&vault, "2026-11-22"); // due 13 December: in 5 days
    sent_on(&vault, "2026-11-29"); // due 20 December: in 12 days, not this week
    draft(&vault);
    fs::create_dir_all(dir.path().join("schedules")).unwrap();
    fs::write( // allow-direct-write
        dir.path().join("schedules/weekly.toml"),
        "client = \"example-tech\"\ncadence = \"weekly\"\nstarts_on = \"2026-11-16\"\n[[lines]]\nservice = \"software-development\"\n",
    )
    .unwrap();
    let d = crate::dashboard::build(&vault, day("2026-12-08")).unwrap();
    let due = Due::of(&d);
    assert_eq!(
        due,
        Due {
            late: 2,
            due_this_week: 1,
            periods_to_bill: 3,
            drafts: 1
        }
    );
    assert_eq!(
        due.text().as_deref(),
        Some("2 invoices late, 1 due this week, 3 periods to bill, 1 draft to send")
    );
    // One of each reads in the singular; a count of nothing is left out.
    let one = Due {
        late: 1,
        periods_to_bill: 1,
        ..Due::default()
    };
    assert_eq!(
        one.text().as_deref(),
        Some("1 invoice late, 1 period to bill")
    );
}

// scenario: NOTIFY-02
#[test]
fn nothing_due_no_notification() {
    let (_dir, vault) = sample();
    let d = crate::dashboard::build(&vault, day("2026-12-08")).unwrap();
    assert_eq!(Due::of(&d), Due::default());
    assert_eq!(Due::default().text(), None);
}

fn at(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
}

// scenario: NOTIFY-03
#[test]
fn once_a_day_from_nine() {
    assert!(!due_now(None, at("2026-12-08 08:30")));
    assert!(due_now(None, at("2026-12-08 09:10")));
    assert!(!due_now(Some(day("2026-12-08")), at("2026-12-08 15:00")));
    assert!(due_now(Some(day("2026-12-08")), at("2026-12-09 09:05")));
    assert!(!due_now(Some(day("2026-12-09")), at("2026-12-09 23:59")));
}
