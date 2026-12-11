//! Date formats for placeholders: `YYYY YY MMMM MMM MM M DD D dddd ddd`, `[text]` literal, any other
//! character as it is. Month and day names in English and Serbian (Latin).

use chrono::{Datelike, NaiveDate};

struct Names {
    months: [&'static str; 12],
    months_short: [&'static str; 12],
    /// Monday first.
    days: [&'static str; 7],
    days_short: [&'static str; 7],
}

const EN: Names = Names {
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    months_short: [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ],
    days: [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ],
    days_short: ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
};

const SR: Names = Names {
    months: [
        "januar",
        "februar",
        "mart",
        "april",
        "maj",
        "jun",
        "jul",
        "avgust",
        "septembar",
        "oktobar",
        "novembar",
        "decembar",
    ],
    months_short: [
        "jan", "feb", "mar", "apr", "maj", "jun", "jul", "avg", "sep", "okt", "nov", "dec",
    ],
    days: [
        "ponedeljak",
        "utorak",
        "sreda",
        "četvrtak",
        "petak",
        "subota",
        "nedelja",
    ],
    days_short: ["pon", "uto", "sre", "čet", "pet", "sub", "ned"],
};

/// Serbian in Latin script: `sr`, `sr-Latn`, `sr-Latn-RS`, `sr-RS` (not `sr-Cyrl`).
pub fn is_serbian(language: &str) -> bool {
    let l = language.trim().to_ascii_lowercase();
    l == "sr" || (l.starts_with("sr-") && !l.contains("cyrl"))
}

/// The names for a language code; `None` when there are none.
fn names(language: &str) -> Option<&'static Names> {
    let l = language.trim().to_ascii_lowercase();
    if l.is_empty() || l == "en" || l.starts_with("en-") {
        Some(&EN)
    } else if is_serbian(&l) {
        Some(&SR)
    } else {
        None
    }
}

/// The formatted date, and whether names were needed in a language that has none (English used).
pub fn format(day: NaiveDate, format: &str, language: &str) -> (String, bool) {
    let found = names(language);
    let n = found.unwrap_or(&EN);
    let mut needed_names = false;
    let mut out = String::new();
    let mut rest = format;
    const TOKENS: [&str; 10] = [
        "YYYY", "YY", "MMMM", "MMM", "MM", "M", "DD", "D", "dddd", "ddd",
    ];
    while let Some(c) = rest.chars().next() {
        if c == '['
            && let Some(end) = rest.find(']')
        {
            out.push_str(&rest[1..end]);
            rest = &rest[end + 1..];
            continue;
        }
        let Some(token) = TOKENS.iter().find(|t| rest.starts_with(**t)) else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        };
        let month = day.month0() as usize;
        let weekday = day.weekday().num_days_from_monday() as usize;
        match *token {
            "YYYY" => out.push_str(&format!("{:04}", day.year())),
            "YY" => out.push_str(&format!("{:02}", day.year().rem_euclid(100))),
            "MMMM" | "MMM" | "dddd" | "ddd" => {
                needed_names = true;
                out.push_str(match *token {
                    "MMMM" => n.months[month],
                    "MMM" => n.months_short[month],
                    "dddd" => n.days[weekday],
                    _ => n.days_short[weekday],
                });
            }
            "MM" => out.push_str(&format!("{:02}", day.month())),
            "M" => out.push_str(&day.month().to_string()),
            "DD" => out.push_str(&format!("{:02}", day.day())),
            _ => out.push_str(&day.day().to_string()),
        }
        rest = &rest[token.len()..];
    }
    (out, needed_names && found.is_none())
}
