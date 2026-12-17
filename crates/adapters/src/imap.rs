//! A copy of a sent email in the account's Sent folder, over IMAP (MAIL-17): sign in, find the
//! folder, APPEND the message marked read, sign out. Only what that needs, so no IMAP library.
//! Blocks: callers run it off the vault lock and the UI's thread, as for SMTP.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use duly_core::email::fail;
use duly_core::email::outgoing::LOCAL_HOSTS;
use duly_core::model::EmailAccount;
use duly_core::vault::Result;

const TIMEOUT: Duration = Duration::from_secs(30);
/// Tried in order when the server marks no folder as Sent.
const SENT_NAMES: [&str; 4] = ["Sent", "Sent Items", "Sent Messages", "INBOX.Sent"];

trait Stream: Read + Write {}
impl<T: Read + Write> Stream for T {}

struct Session {
    io: BufReader<Box<dyn Stream>>,
    host: String,
    tag: u32,
}

/// Appends `message` (as it was sent) to the Sent folder of `account`, signed in with `password`.
pub fn save_copy(account: &EmailAccount, password: Option<&str>, message: &[u8]) -> Result<()> {
    let mut s = Session::open(account)?;
    let result = s.copy(account, password, message);
    // Signing out is a courtesy: the copy is saved or not by then.
    let _ = s.command("LOGOUT");
    result
}

impl Session {
    fn open(account: &EmailAccount) -> Result<Session> {
        let host = account.imap_host();
        if host.is_empty() {
            return Err(fail("Add the IMAP server copies are saved through."));
        }
        let port = account.imap_port();
        let tcp = TcpStream::connect((host.as_str(), port))
            .map_err(|e| fail(format!("Couldn't reach {host}:{port}: {e}")))?;
        let _ = tcp.set_read_timeout(Some(TIMEOUT));
        let _ = tcp.set_write_timeout(Some(TIMEOUT));
        // Plain only to a server on this computer with an account that sends unencrypted too.
        let plain = account.security == "none" && LOCAL_HOSTS.contains(&host.as_str());
        let io: Box<dyn Stream> =
            if plain {
                Box::new(tcp)
            } else {
                let tls = native_tls::TlsConnector::new().map_err(|e| fail(e.to_string()))?;
                Box::new(tls.connect(&host, tcp).map_err(|e| {
                    fail(format!("Couldn't open a secure connection to {host}: {e}"))
                })?)
            };
        let mut s = Session {
            io: BufReader::new(io),
            host,
            tag: 0,
        };
        let greeting = s.line()?;
        if !greeting.starts_with("* OK") && !greeting.starts_with("* PREAUTH") {
            return Err(fail(format!(
                "{} didn't greet as an IMAP server: {greeting}",
                s.host
            )));
        }
        Ok(s)
    }

    fn copy(
        &mut self,
        account: &EmailAccount,
        password: Option<&str>,
        message: &[u8],
    ) -> Result<()> {
        let user = account.username();
        let password = password.unwrap_or("");
        let login = format!("LOGIN {} {}", quoted(user)?, quoted(password)?);
        if let Err(e) = self.command(&login) {
            return Err(fail(format!(
                "{} didn't accept the user name and password for the Sent copy: {}",
                self.host,
                // The server's words, never the command (it holds the password).
                e.0
            )));
        }
        let folder = match account.sent_folder() {
            Some(f) => f.to_owned(),
            None => self.find_sent()?,
        };
        self.append(&folder, message)
    }

    /// The folder the server marks `\Sent` (RFC 6154), else the first of [`SENT_NAMES`] it has.
    fn find_sent(&mut self) -> Result<String> {
        let lines = self
            .command("LIST \"\" \"*\"")
            .map_err(|e| fail(format!("{} didn't list its folders: {}", self.host, e.0)))?;
        let folders: Vec<(String, bool)> = lines.iter().filter_map(|l| list_entry(l)).collect();
        if let Some((name, _)) = folders.iter().find(|(_, sent)| *sent) {
            return Ok(name.clone());
        }
        for want in SENT_NAMES {
            if let Some((name, _)) = folders.iter().find(|(n, _)| n.eq_ignore_ascii_case(want)) {
                return Ok(name.clone());
            }
        }
        Err(fail(format!(
            "{} has no Sent folder that Duly could find. Name it in the account's settings.",
            self.host
        )))
    }

    fn append(&mut self, folder: &str, message: &[u8]) -> Result<()> {
        let message = crlf(message);
        let tag = self.next_tag();
        let head = format!(
            "{tag} APPEND {} (\\Seen) {{{}}}\r\n",
            quoted(folder)?,
            message.len()
        );
        self.write(head.as_bytes())?;
        // The server asks for the message with "+"; anything else is its refusal.
        let go = self.line()?;
        if !go.starts_with('+') {
            return Err(fail(format!(
                "{} didn't take the copy for {folder}: {}",
                self.host,
                after_tag(&go)
            )));
        }
        self.write(&message)?;
        self.write(b"\r\n")?;
        self.finish(&tag).map(|_| ()).map_err(|e| {
            fail(format!(
                "{} didn't save the copy in {folder}: {}",
                self.host, e.0
            ))
        })
    }

    fn next_tag(&mut self) -> String {
        self.tag += 1;
        format!("d{}", self.tag)
    }

    /// Sends one command; its untagged lines on OK, the server's words otherwise.
    fn command(&mut self, command: &str) -> std::result::Result<Vec<String>, Refused> {
        let tag = self.next_tag();
        self.write(format!("{tag} {command}\r\n").as_bytes())
            .map_err(|e| Refused(e.to_string()))?;
        self.finish(&tag)
    }

    fn finish(&mut self, tag: &str) -> std::result::Result<Vec<String>, Refused> {
        let mut untagged = Vec::new();
        loop {
            let line = self.line().map_err(|e| Refused(e.to_string()))?;
            if let Some(rest) = line.strip_prefix(tag).and_then(|r| r.strip_prefix(' ')) {
                return if rest.starts_with("OK") {
                    Ok(untagged)
                } else {
                    Err(Refused(rest.trim().to_owned()))
                };
            }
            untagged.push(line);
        }
    }

    fn line(&mut self) -> Result<String> {
        let mut line = String::new();
        let read = self
            .io
            .read_line(&mut line)
            .map_err(|e| fail(format!("{} stopped answering: {e}", self.host)))?;
        if read == 0 {
            return Err(fail(format!("{} closed the connection.", self.host)));
        }
        Ok(line.trim_end_matches(['\r', '\n']).to_owned())
    }

    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let out = self.io.get_mut();
        out.write_all(bytes)
            .and_then(|()| out.flush())
            .map_err(|e| fail(format!("Couldn't write to {}: {e}", self.host)))
    }
}

/// What the server said when it refused a command.
struct Refused(String);

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// An IMAP quoted string. A line break can't be in one, and text outside ASCII isn't allowed in
/// one either.
fn quoted(text: &str) -> Result<String> {
    if text.contains(['\r', '\n']) || !text.is_ascii() {
        return Err(fail(
            "The user name, password and folder for the Sent copy can only hold plain letters, digits and signs.",
        ));
    }
    Ok(format!(
        "\"{}\"",
        text.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

/// `* LIST (\HasNoChildren \Sent) "/" "Sent Items"` → ("Sent Items", true).
fn list_entry(line: &str) -> Option<(String, bool)> {
    let rest = line.strip_prefix("* LIST ")?;
    let close = rest.find(')')?;
    let flags = &rest[..close];
    let sent = flags
        .split_whitespace()
        .any(|f| f.trim_start_matches('(').eq_ignore_ascii_case("\\Sent"));
    // After the flags: the delimiter (quoted or NIL), then the name (quoted or an atom).
    let rest = rest[close + 1..].trim_start();
    let rest = if let Some(r) = rest.strip_prefix("NIL") {
        r
    } else {
        let r = rest.strip_prefix('"')?;
        let end = r.find('"')?;
        &r[end + 1..]
    };
    let name = rest.trim();
    let name = match name.strip_prefix('"').and_then(|n| n.strip_suffix('"')) {
        Some(n) => n.replace("\\\"", "\"").replace("\\\\", "\\"),
        None => name.to_owned(),
    };
    Some((name, sent))
}

fn after_tag(line: &str) -> &str {
    line.split_once(' ').map_or(line, |(_, rest)| rest.trim())
}

/// Every line ending as CRLF, as IMAP wants a message.
fn crlf(message: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(message.len() + message.len() / 40);
    let mut prev = 0u8;
    for &b in message {
        if b == b'\n' && prev != b'\r' {
            out.push(b'\r');
        }
        out.push(b);
        prev = b;
    }
    out
}

#[cfg(test)]
mod tests;
