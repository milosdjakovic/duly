use super::*;

fn d(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}
fn span(a: &str, b: &str) -> Span {
    Span {
        start: d(a),
        end: d(b),
    }
}

#[test]
fn weeks_follow_the_first_monday() {
    assert_eq!(
        nth("weekly", d("2026-01-05"), 0),
        Some(span("2026-01-05", "2026-01-11"))
    );
    assert_eq!(
        nth("weekly", d("2026-01-05"), 35),
        Some(span("2026-09-07", "2026-09-13"))
    );
    assert_eq!(
        nth("biweekly", d("2026-01-05"), 1),
        Some(span("2026-01-19", "2026-02-01"))
    );
    assert_eq!(nth("never", d("2026-01-05"), 0), None);
}

#[test]
fn months_keep_their_day_and_end_the_day_before_the_next() {
    assert_eq!(
        nth("monthly", d("2026-01-31"), 1),
        Some(span("2026-02-28", "2026-03-30"))
    );
    assert_eq!(
        nth("monthly", d("2026-01-01"), 11),
        Some(span("2026-12-01", "2026-12-31"))
    );
    assert_eq!(
        nth("quarterly", d("2026-01-01"), 1),
        Some(span("2026-04-01", "2026-06-30"))
    );
    assert_eq!(
        nth("yearly", d("2025-03-01"), 1),
        Some(span("2026-03-01", "2027-02-28"))
    );
}

#[test]
fn a_week_shows_monday_to_friday() {
    assert_eq!(
        shown(span("2026-09-07", "2026-09-13"), Some("workweek")),
        span("2026-09-07", "2026-09-11")
    );
    assert_eq!(
        shown(span("2026-09-07", "2026-09-13"), Some("full")),
        span("2026-09-07", "2026-09-13")
    );
    // A month starting on a Saturday shows from the Monday.
    assert_eq!(
        shown(span("2026-08-01", "2026-08-31"), Some("workweek")),
        span("2026-08-03", "2026-08-31")
    );
}

#[test]
fn to_bill_is_every_week_over_since_the_last_billed() {
    let weeks = to_bill(
        "weekly",
        d("2026-01-05"),
        Some(d("2026-09-04")),
        d("2026-09-30"),
        false,
    );
    assert_eq!(
        weeks,
        [
            span("2026-09-07", "2026-09-13"),
            span("2026-09-14", "2026-09-20"),
            span("2026-09-21", "2026-09-27")
        ]
    );
    // The week under way counts when billing at the start of the week.
    let with = to_bill(
        "weekly",
        d("2026-01-05"),
        Some(d("2026-09-04")),
        d("2026-09-30"),
        true,
    );
    assert_eq!(with.last(), Some(&span("2026-09-28", "2026-10-04")));
    // Nothing billed yet: from the first period.
    assert_eq!(
        to_bill("weekly", d("2026-09-07"), None, d("2026-09-14"), false),
        [span("2026-09-07", "2026-09-13")]
    );
    assert!(to_bill("weekly", d("2026-09-07"), None, d("2026-09-10"), false).is_empty());
}

#[test]
fn next_is_the_period_after_the_last_billed_over_or_not() {
    assert_eq!(
        next("weekly", d("2026-01-05"), Some(d("2026-09-04"))),
        Some(span("2026-09-07", "2026-09-13"))
    );
    assert_eq!(
        next("weekly", d("2026-01-05"), None),
        Some(span("2026-01-05", "2026-01-11"))
    );
}

#[test]
fn a_range_is_the_periods_starting_in_it() {
    let r = starting_between("weekly", d("2026-01-05"), d("2026-06-01"), d("2026-06-30"));
    assert_eq!(r.len(), 5);
    assert_eq!(r[0], span("2026-06-01", "2026-06-07"));
    assert_eq!(r[4], span("2026-06-29", "2026-07-05"));
}

#[test]
fn a_period_is_to_bill_on_its_last_day() {
    // Week 7 to 13 Sep: on Sunday the 13th it's over for billing.
    let weeks = to_bill("weekly", d("2026-09-07"), None, d("2026-09-13"), false);
    assert_eq!(weeks, [span("2026-09-07", "2026-09-13")]);
}
