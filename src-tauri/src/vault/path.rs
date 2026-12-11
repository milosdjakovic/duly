use std::fmt;

use super::{Result, VaultError};

/// A path inside the vault, with `/` separators, e.g. `clients/acme.toml`. The empty path is the
/// vault root. It can never point outside the vault: no `..`, `.`, empty or absolute segments.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VaultPath(String);

impl VaultPath {
    pub fn root() -> Self {
        Self(String::new())
    }

    pub fn new(path: &str) -> Result<Self> {
        if path.is_empty() {
            return Ok(Self::root());
        }
        for segment in path.split('/') {
            check_segment(segment).map_err(|_| VaultError::InvalidPath {
                path: path.to_string(),
            })?;
        }
        Ok(Self(path.to_string()))
    }

    /// A path written in the code, known to be valid. Checked in debug builds.
    pub(crate) fn fixed(path: &'static str) -> Self {
        debug_assert!(Self::new(path).is_ok(), "invalid fixed path {path}");
        Self(path.to_string())
    }

    /// Appends one segment (a file or folder name).
    pub fn join(&self, segment: &str) -> Result<Self> {
        check_segment(segment).map_err(|_| VaultError::InvalidPath {
            path: format!("{}/{segment}", self.0),
        })?;
        Ok(if self.0.is_empty() {
            Self(segment.to_string())
        } else {
            Self(format!("{}/{segment}", self.0))
        })
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn segments(&self) -> impl Iterator<Item = &str> {
        self.0.split('/').filter(|s| !s.is_empty())
    }

    pub fn file_name(&self) -> Option<&str> {
        self.segments().last()
    }

    pub fn is_root(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for VaultPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

fn check_segment(segment: &str) -> std::result::Result<(), ()> {
    let bad = segment.is_empty()
        || segment == "."
        || segment == ".."
        || segment
            .chars()
            .any(|c| matches!(c, '/' | '\\' | ':' | '\0') || c.is_control());
    if bad { Err(()) } else { Ok(()) }
}

/// Checks a record name used as a file or folder name: `a-z`, `0-9` and `-`, not starting or
/// ending with `-`.
pub fn validate_slug(slug: &str) -> Result<()> {
    let ok = !slug.is_empty()
        && slug.len() <= 100
        && !slug.starts_with('-')
        && !slug.ends_with('-')
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(VaultError::InvalidSlug {
            slug: slug.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_paths_leaving_the_vault() {
        for bad in ["../x", "a/../b", "/etc", "a//b", "a/", "./a", "a\\b", "c:x"] {
            assert!(VaultPath::new(bad).is_err(), "{bad}");
        }
        assert!(VaultPath::root().join("..").is_err());
    }

    #[test]
    fn accepts_normal_paths() {
        let p = VaultPath::new("clients/acme.toml").unwrap();
        assert_eq!(p.file_name(), Some("acme.toml"));
        assert_eq!(
            VaultPath::root().join("vault.toml").unwrap().as_str(),
            "vault.toml"
        );
        // File names from sync services are valid paths (just not valid slugs).
        assert!(VaultPath::new("invoices/INV-0042 (1).toml").is_ok());
    }

    #[test]
    fn validates_slugs() {
        for good in ["acme", "acme-studio", "ex-37-2026", "a1"] {
            assert!(validate_slug(good).is_ok(), "{good}");
        }
        for bad in ["", "../x", "A b", "Acme", "-a", "a-", "a_b", "a.b", "ć"] {
            assert!(validate_slug(bad).is_err(), "{bad}");
        }
    }
}
