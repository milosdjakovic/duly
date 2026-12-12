//! The agent guide: `AGENTS.md` (and a one-line `CLAUDE.md`) at the top of the vault, telling AI
//! agents what the folder is and the rules for editing it. The app owns only the text between the
//! markers; everything else in the file is the user's.

use crate::vault::{Result, VaultPath, VaultStore, migrations};

pub const START: &str = "<!-- app:start -->";
pub const END: &str = "<!-- app:end -->";

/// What happened to the guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideChange {
    Written,
    Unchanged,
    /// There is no `AGENTS.md` (the user deleted it); it stays deleted.
    Absent,
    /// The markers are gone, so the user owns the whole file; it's left alone.
    UserOwned,
}

/// The app's section, markers included.
pub fn section() -> String {
    let body = include_str!("guide.md").replace("{version}", &migrations::CURRENT.to_string());
    format!("{START}\n{}\n{END}", body.trim_end())
}

const AGENTS: &str = "AGENTS.md";
const CLAUDE: &str = "CLAUDE.md";
const NEW_TAIL: &str = "\n\n## Your own rules\n\nWrite anything below; the app never changes it.\n";

/// The text with the app's section replaced, or `None` if the markers aren't both there.
fn replace_section(text: &str) -> Option<String> {
    let start = text.find(START)?;
    let end = start + text[start..].find(END)? + END.len();
    Some(format!("{}{}{}", &text[..start], section(), &text[end..]))
}

fn write_if_changed(
    store: &dyn VaultStore,
    path: &VaultPath,
    old: &str,
    new: String,
) -> Result<GuideChange> {
    if old == new {
        return Ok(GuideChange::Unchanged);
    }
    store.write(path, &new)?;
    Ok(GuideChange::Written)
}

/// Brings the app's section up to date when a vault opens. Never creates the file.
pub fn update(store: &dyn VaultStore) -> Result<GuideChange> {
    let path = VaultPath::fixed(AGENTS);
    let Some(text) = store.read(&path)? else {
        return Ok(GuideChange::Absent);
    };
    match replace_section(&text) {
        Some(new) => write_if_changed(store, &path, &text, new),
        None => Ok(GuideChange::UserOwned),
    }
}

/// Writes the guide on create, make and repair: like [`restore`], but an `AGENTS.md` the user
/// already has without markers (e.g. in a code repository) is left exactly as it is.
pub fn install(store: &dyn VaultStore) -> Result<GuideChange> {
    if store.read(&VaultPath::fixed(AGENTS))?.is_none() {
        return restore(store);
    }
    let change = update(store)?;
    let claude = VaultPath::fixed(CLAUDE);
    if store.read(&claude)?.is_none() {
        store.write(&claude, "@AGENTS.md\n")?;
        return Ok(GuideChange::Written);
    }
    Ok(change)
}

/// Writes the guide for "Restore agent guide": creates the files
/// if missing, refreshes the app's section, or puts it back at the top if the markers are gone.
/// An existing `CLAUDE.md` is never changed.
pub fn restore(store: &dyn VaultStore) -> Result<GuideChange> {
    let path = VaultPath::fixed(AGENTS);
    let change = match store.read(&path)? {
        None => {
            store.write(&path, &format!("{}{NEW_TAIL}", section()))?;
            GuideChange::Written
        }
        Some(text) => {
            let new = replace_section(&text)
                .unwrap_or_else(|| format!("{}\n\n{}", section(), text.trim_start()));
            write_if_changed(store, &path, &text, new)?
        }
    };
    let claude = VaultPath::fixed(CLAUDE);
    if store.read(&claude)?.is_none() {
        store.write(&claude, "@AGENTS.md\n")?;
        return Ok(GuideChange::Written);
    }
    Ok(change)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::vault::FileVault;

    fn vault() -> (tempfile::TempDir, FileVault) {
        let d = tempfile::tempdir().unwrap();
        let v = FileVault::open(d.path()).unwrap();
        (d, v)
    }

    fn read(d: &tempfile::TempDir, name: &str) -> String {
        fs::read_to_string(d.path().join(name)).unwrap()
    }

    fn put(d: &tempfile::TempDir, name: &str, text: &str) {
        fs::write(d.path().join(name), text).unwrap(); // allow-direct-write
    }

    #[test]
    fn the_section_names_the_format_version_and_the_rules() {
        let s = section();
        assert!(
            s.starts_with(&format!("{START}\n# This folder is an invoicing vault\n")),
            "{s}"
        );
        assert!(s.ends_with(&format!("\n{END}")), "{s}");
        assert!(s.contains(&format!("Format version: {}", migrations::CURRENT)));
        for rule in [
            "minor units",
            "format_version",
            "passwords",
            ".duly/",
            "sent",
        ] {
            assert!(s.contains(rule), "missing rule {rule}");
        }
    }

    // scenario: SETUP-02
    #[test]
    fn restore_in_an_empty_vault_writes_both_files() {
        let (d, v) = vault();
        assert_eq!(restore(&v).unwrap(), GuideChange::Written);
        assert_eq!(
            read(&d, "AGENTS.md"),
            format!(
                "{}\n\n## Your own rules\n\nWrite anything below; the app never changes it.\n",
                section()
            )
        );
        assert_eq!(read(&d, "CLAUDE.md"), "@AGENTS.md\n");
    }

    // scenario: SETUP-11
    #[test]
    fn updating_keeps_the_users_text_around_the_section() {
        let (d, v) = vault();
        put(
            &d,
            "AGENTS.md",
            &format!(
                "Always CC my accountant.\n\n{START}\nold rules\n{END}\n\n- Prices in EUR only.\n"
            ),
        );
        assert_eq!(update(&v).unwrap(), GuideChange::Written);
        assert_eq!(
            read(&d, "AGENTS.md"),
            format!(
                "Always CC my accountant.\n\n{}\n\n- Prices in EUR only.\n",
                section()
            )
        );
        assert_eq!(update(&v).unwrap(), GuideChange::Unchanged);
    }

    // scenario: SETUP-11
    #[test]
    fn a_deleted_guide_is_not_brought_back_by_updates() {
        let (d, v) = vault();
        assert_eq!(update(&v).unwrap(), GuideChange::Absent);
        assert!(!d.path().join("AGENTS.md").exists());
        assert!(!d.path().join("CLAUDE.md").exists());
    }

    // scenario: SETUP-11
    #[test]
    fn a_guide_without_markers_belongs_to_the_user() {
        let (d, v) = vault();
        put(&d, "AGENTS.md", "My own guide.\n");
        assert_eq!(update(&v).unwrap(), GuideChange::UserOwned);
        assert_eq!(read(&d, "AGENTS.md"), "My own guide.\n");
    }

    // scenario: SETUP-11
    #[test]
    fn restore_puts_the_section_back_on_top_and_keeps_the_rest() {
        let (d, v) = vault();
        put(&d, "AGENTS.md", "My own guide.\n");
        put(&d, "CLAUDE.md", "Use British spelling.\n");
        assert_eq!(restore(&v).unwrap(), GuideChange::Written);
        assert_eq!(
            read(&d, "AGENTS.md"),
            format!("{}\n\nMy own guide.\n", section())
        );
        assert_eq!(read(&d, "CLAUDE.md"), "Use British spelling.\n");
    }
}
