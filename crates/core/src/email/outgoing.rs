//! An email as the core prepares it, before an adapter (SMTP today) builds and sends it, and the
//! address rules the core checks itself (decision 0032).

use super::fail;
use crate::vault::Result;

/// Hosts `security = "none"` may use: a server on this computer.
pub const LOCAL_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

/// A file in the email: inline ones are shown in the HTML by `cid:<name>`.
#[derive(Debug, Clone)]
pub struct Part {
    pub name: String,
    pub content_type: String,
    pub bytes: Vec<u8>,
}

/// One email, before it's built.
#[derive(Debug, Clone, Default)]
pub struct Outgoing {
    pub from: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub text: String,
    pub html: Option<String>,
    pub inline: Vec<Part>,
    pub attachments: Vec<Part>,
}

const ATEXT: &str = "!#$%&'*+-/=?^_`{|}~";

fn atom(text: &str, extra: &str) -> bool {
    !text.is_empty()
        && text.split('.').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_alphanumeric() || extra.contains(c))
        })
}

/// `a@b.c`: a local part of letters, digits and the usual symbols (or a quoted one), and a domain
/// of labels (or an `[address]`). The SMTP adapter's own parser agrees (its tests check a table).
pub fn is_address(text: &str) -> bool {
    let Some((local, domain)) = text.rsplit_once('@') else {
        return false;
    };
    let local_ok = if local.len() >= 2 && local.starts_with('"') && local.ends_with('"') {
        let inner = &local[1..local.len() - 1];
        !inner.contains(['\r', '\n'])
            && !inner.replace("\\\\", "").replace("\\\"", "").contains('"')
    } else {
        atom(local, ATEXT)
    };
    let domain_ok = if domain.starts_with('[') && domain.ends_with(']') {
        domain.len() > 2 && !domain[1..domain.len() - 1].contains(['[', ']', '\\', ' '])
    } else {
        atom(domain, "-")
            && domain
                .split('.')
                .all(|l| !l.starts_with('-') && !l.ends_with('-'))
    };
    local_ok && domain_ok
}

/// `"Name <a@b.c>"` or `"a@b.c"`; a newline can never get in.
pub fn check_mailbox(text: &str) -> Result<()> {
    let text = text.trim();
    let bad = || {
        fail(format!(
            "\"{}\" isn't an email address.",
            text.replace(['\r', '\n'], " ")
        ))
    };
    if text.contains(['\r', '\n']) {
        return Err(bad());
    }
    let address = match text.rfind('<') {
        Some(i) if text.ends_with('>') => {
            let name = text[..i].trim();
            let quoted = name.len() >= 2 && name.starts_with('"') && name.ends_with('"');
            if !quoted && name.contains(['<', '>', '"', '@', ',', ';', ':']) {
                return Err(bad());
            }
            &text[i + 1..text.len() - 1]
        }
        Some(_) => return Err(bad()),
        None => text,
    };
    if is_address(address.trim()) {
        Ok(())
    } else {
        Err(bad())
    }
}
