use serde::Serialize;

/// Errors from vault access. Serializable so commands can return them to the UI as-is.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, specta::Type)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum VaultError {
    #[error("{path} is not a folder")]
    NotAFolder { path: String },

    #[error("invalid path \"{path}\"")]
    InvalidPath { path: String },

    #[error("invalid name \"{slug}\": use lowercase letters, digits and dashes")]
    InvalidSlug { slug: String },

    #[error("{path}: file not found")]
    NotFound { path: String },

    #[error("{path}: {message}")]
    Io { path: String, message: String },

    #[error("{path}: not valid TOML: {message}")]
    Parse { path: String, message: String },

    #[error("{path}: {message}")]
    Invalid { path: String, message: String },

    /// Sending email failed, or an account can't be used; the message says why.
    #[error("{message}")]
    Email { message: String },

    #[error(
        "{path} uses format version {found}, but this version of Duly supports up to {supported}. Update Duly to open it."
    )]
    TooNew {
        path: String,
        found: u32,
        supported: u32,
    },
}

impl VaultError {
    pub(crate) fn io(path: impl ToString, err: std::io::Error) -> Self {
        let message = if crate::cloud::is_offline(&err) {
            "This file is in iCloud and isn't on this Mac yet. Open it in Finder once to download \
             it, then try again."
                .to_owned()
        } else {
            err.to_string()
        };
        Self::Io {
            path: path.to_string(),
            message,
        }
    }
}
