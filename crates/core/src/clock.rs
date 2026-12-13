//! The current time as the app writes it. Logic takes times passed in; only entry points call these.

/// Now, as stored in the vault and history: `2026-12-07T10:30:00+01:00`.
pub fn now() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

/// For file names: `2026-12-07_10-30-00`.
pub fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// Today in the machine's time zone. A debug build started with `AGENT_TODAY=YYYY-MM-DD` takes
/// that day instead, so the e2e run gives the same weeks and numbers on any day (e2e/run.py).
pub fn today() -> chrono::NaiveDate {
    #[cfg(debug_assertions)]
    if let Some(day) = std::env::var("AGENT_TODAY")
        .ok()
        .and_then(|d| chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok())
    {
        return day;
    }
    chrono::Local::now().date_naive()
}
