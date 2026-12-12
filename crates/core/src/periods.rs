//! Cadence math: the periods a schedule bills, which of them are still to bill, and how a period
//! reads (a week shown Monday to Friday). Pure dates: the caller passes today. (F013)

use chrono::{Datelike, Days, Months, NaiveDate, Weekday};

/// A period's days, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

/// The `n`th period (from 0) of a cadence that started on `first`; none for an unknown cadence.
pub fn nth(cadence: &str, first: NaiveDate, n: u32) -> Option<Span> {
    let at = |k: u32| -> Option<NaiveDate> {
        match cadence {
            "weekly" => first.checked_add_days(Days::new(7 * u64::from(k))),
            "biweekly" => first.checked_add_days(Days::new(14 * u64::from(k))),
            "monthly" => first.checked_add_months(Months::new(k)),
            "quarterly" => first.checked_add_months(Months::new(3 * k)),
            "yearly" => first.checked_add_months(Months::new(12 * k)),
            _ => None,
        }
    };
    let start = at(n)?;
    let end = at(n + 1)?.pred_opt()?;
    Some(Span { start, end })
}

/// Every period that starts within `from..=to`, in order.
pub fn starting_between(
    cadence: &str,
    first: NaiveDate,
    from: NaiveDate,
    to: NaiveDate,
) -> Vec<Span> {
    let mut out = Vec::new();
    for n in 0..10_000 {
        let Some(p) = nth(cadence, first, n) else {
            break;
        };
        if p.start > to {
            break;
        }
        if p.start >= from {
            out.push(p);
        }
    }
    out
}

/// The periods still to bill: those starting after `billed_until` (or from `first`) that are over
/// by `today`, plus the one under way when `current` is set.
pub fn to_bill(
    cadence: &str,
    first: NaiveDate,
    billed_until: Option<NaiveDate>,
    today: NaiveDate,
    current: bool,
) -> Vec<Span> {
    let from = billed_until.and_then(|d| d.succ_opt()).unwrap_or(first);
    starting_between(cadence, first, from, today)
        .into_iter()
        .filter(|p| p.end < today || (current && p.start <= today) || p.end == today)
        .collect()
}

/// The next period after `billed_until`, over or not: what "generate now" makes.
pub fn next(cadence: &str, first: NaiveDate, billed_until: Option<NaiveDate>) -> Option<Span> {
    let from = billed_until.and_then(|d| d.succ_opt()).unwrap_or(first);
    (0..10_000)
        .map_while(|n| nth(cadence, first, n))
        .find(|p| p.start >= from)
}

/// How a period reads on the invoice: `workweek` drops weekend days at both ends.
pub fn shown(p: Span, display: Option<&str>) -> Span {
    if display != Some("workweek") {
        return p;
    }
    let weekend = |d: NaiveDate| matches!(d.weekday(), Weekday::Sat | Weekday::Sun);
    let (mut start, mut end) = (p.start, p.end);
    while weekend(start) && start < end {
        start = start.succ_opt().unwrap_or(start);
    }
    while weekend(end) && end > start {
        end = end.pred_opt().unwrap_or(end);
    }
    Span { start, end }
}

#[cfg(test)]
mod tests;
