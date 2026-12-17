//! The day's notification of what is due (#3): counts from the dashboard, and when to show it.
//! It only tells: nothing is sent, billed or reminded by itself (decision 0031).

use chrono::{NaiveDate, NaiveDateTime, Timelike};
use serde::Serialize;

use crate::dashboard::Dashboard;

/// The hour from which the day's notification shows.
pub const FROM_HOUR: u32 = 9;

/// How many days ahead "due this week" looks.
pub const WEEK_DAYS: i64 = 7;

/// What is due, counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct Due {
    pub late: u32,
    pub due_this_week: u32,
    pub periods_to_bill: u32,
    pub drafts: u32,
}

impl Due {
    pub fn of(d: &Dashboard) -> Self {
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        Self {
            late: count(d.late.len()),
            due_this_week: count(d.due_soon.iter().filter(|l| l.days <= WEEK_DAYS).count()),
            periods_to_bill: count(d.to_bill.iter().map(|s| s.to_bill.len()).sum()),
            drafts: count(d.drafts.len()),
        }
    }

    /// One line, as the notification and the menu bar's menu say it; none when nothing is due.
    pub fn text(&self) -> Option<String> {
        let plural = |n: u32, one: &str, many: &str| {
            if n == 1 {
                one.to_owned()
            } else {
                many.to_owned()
            }
        };
        let parts: Vec<String> = [
            (
                self.late,
                plural(self.late, "invoice late", "invoices late"),
            ),
            (self.due_this_week, "due this week".to_owned()),
            (
                self.periods_to_bill,
                plural(self.periods_to_bill, "period to bill", "periods to bill"),
            ),
            (
                self.drafts,
                plural(self.drafts, "draft to send", "drafts to send"),
            ),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

/// Whether the day's notification shows now: from `FROM_HOUR`, once a day.
pub fn due_now(last: Option<NaiveDate>, now: NaiveDateTime) -> bool {
    now.hour() >= FROM_HOUR && last.is_none_or(|l| l < now.date())
}

#[cfg(test)]
mod tests;
