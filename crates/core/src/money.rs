//! Minor units per currency, from ISO 4217 (decision 0009): the one table amounts are scaled by.
//! The UI keeps the same table in `src/lib/money.ts`; a test checks the two agree.

/// Currencies whose minor unit isn't 2 digits (ISO 4217, list one).
pub const NOT_TWO: [(&str, u32); 26] = [
    ("BHD", 3),
    ("BIF", 0),
    ("CLF", 4),
    ("CLP", 0),
    ("DJF", 0),
    ("GNF", 0),
    ("IQD", 3),
    ("ISK", 0),
    ("JOD", 3),
    ("JPY", 0),
    ("KMF", 0),
    ("KRW", 0),
    ("KWD", 3),
    ("LYD", 3),
    ("OMR", 3),
    ("PYG", 0),
    ("RWF", 0),
    ("TND", 3),
    ("UGX", 0),
    ("UYI", 0),
    ("UYW", 4),
    ("VND", 0),
    ("VUV", 0),
    ("XAF", 0),
    ("XOF", 0),
    ("XPF", 0),
];

/// Digits after the decimal point for a currency code; 2 for any other code.
pub fn minor_digits(currency: &str) -> u32 {
    NOT_TWO
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(currency))
        .map_or(2, |(_, d)| *d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minor_units_follow_iso_4217() {
        assert_eq!(minor_digits("EUR"), 2);
        assert_eq!(minor_digits("HUF"), 2);
        assert_eq!(minor_digits("JPY"), 0);
        assert_eq!(minor_digits("kwd"), 3);
        assert_eq!(minor_digits("XYZ"), 2);
    }

    #[test]
    fn the_ui_has_the_same_table() {
        let ts = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/lib/money.ts"),
        )
        .unwrap();
        let start = ts.find("const NOT_TWO").expect("NOT_TWO in money.ts");
        let block = &ts[start..ts[start..].find("};").unwrap() + start];
        let mut ui: Vec<(String, u32)> = block
            .lines()
            .filter_map(|l| {
                let (k, v) = l.trim().trim_end_matches(',').split_once(':')?;
                Some((k.trim().to_string(), v.trim().parse().ok()?))
            })
            .collect();
        ui.sort();
        let rust: Vec<(String, u32)> = NOT_TWO.iter().map(|(c, d)| (c.to_string(), *d)).collect();
        assert_eq!(ui, rust);
    }
}
