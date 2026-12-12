//! Opening, creating and repairing vault folders (F004). Decides what a chosen folder is before
//! anything is written to it. See docs/product/behaviour/setup.md.

mod actions;
pub mod guide;
mod inspect;

pub use actions::{Outcome, Problem, create, open, problems, repair};
pub use guide::GuideChange;
pub(crate) use inspect::VAULT_FOLDERS;
pub use inspect::{FolderState, Found, inspect, inspect_patiently};

/// The line number in a TOML parse error message ("… at line 3, column 7"), if there is one.
pub(crate) fn error_line(message: &str) -> Option<u32> {
    let rest = &message[message.find("line ")? + 5..];
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The explanation in a TOML error message, without the heading and the source excerpt:
/// all lines after the `^` marker, joined.
pub(crate) fn error_summary(message: &str) -> String {
    let lines: Vec<&str> = message.lines().collect();
    let start = lines
        .iter()
        .rposition(|l| l.trim_start().starts_with('|'))
        .map_or(0, |i| i + 1);
    let text: Vec<&str> = lines[start..]
        .iter()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with("TOML parse error"))
        .collect();
    text.join("; ")
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_error_summary_keeps_every_explanation_line() {
        let message = "TOML parse error at line 1, column 14\n  |\n1 | codes = [1, 2\n  |              ^\ninvalid array\nexpected `]`\n";
        assert_eq!(super::error_summary(message), "invalid array; expected `]`");
        assert_eq!(super::error_line(message), Some(1));
        assert_eq!(
            super::error_summary("permission denied"),
            "permission denied"
        );
    }
}
