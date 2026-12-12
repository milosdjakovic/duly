//! The current time as the app writes it. Logic takes times passed in; only entry points call these.

/// Now, as stored in the vault and history: `2026-12-07T10:30:00+01:00`.
pub fn now() -> String {
    chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false)
}

/// For file names: `2026-12-07_10-30-00`.
pub fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string()
}

/// Today in the machine's time zone.
pub fn today() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}
