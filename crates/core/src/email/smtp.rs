//! Building and sending one email over SMTP. Sending blocks: callers run it off the vault lock
//! and off the UI's thread.

use std::net::Ipv4Addr;
use std::time::Duration;

use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::extension::ClientId;
use lettre::{Message, SmtpTransport, Transport};

use super::fail;
use crate::model::EmailAccount;
use crate::ports::{Mailer, Secrets};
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

/// `"Name <a@b.c>"` or `"a@b.c"`; a newline can never get in.
pub fn mailbox(text: &str) -> Result<Mailbox> {
    let text = text.trim();
    if text.contains(['\r', '\n']) {
        return Err(fail(format!(
            "\"{}\" isn't an email address.",
            text.replace(['\r', '\n'], " ")
        )));
    }
    text.parse::<Mailbox>()
        .map_err(|_| fail(format!("\"{text}\" isn't an email address.")))
}

/// One line, for headers.
fn one_line(text: &str) -> String {
    text.split(['\r', '\n'])
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn content_type(text: &str) -> Result<ContentType> {
    ContentType::parse(text).map_err(|e| fail(format!("{text}: {e}")))
}

/// The email and its Message-ID.
pub fn build(o: &Outgoing) -> Result<(Message, String)> {
    let from = mailbox(&o.from)?;
    // Random, at the sender's domain: never this computer's name.
    let id = format!(
        "<{}@{}>",
        uuid::Uuid::new_v4().simple(),
        from.email.domain()
    );
    let mut b = Message::builder()
        .from(from)
        .subject(one_line(&o.subject))
        .message_id(Some(id));
    if o.to.iter().all(|t| t.trim().is_empty()) {
        return Err(fail("Add who the email goes to."));
    }
    for t in o.to.iter().filter(|t| !t.trim().is_empty()) {
        b = b.to(mailbox(t)?);
    }
    for t in o.cc.iter().filter(|t| !t.trim().is_empty()) {
        b = b.cc(mailbox(t)?);
    }
    for t in o.bcc.iter().filter(|t| !t.trim().is_empty()) {
        b = b.bcc(mailbox(t)?);
    }

    let body = match &o.html {
        None => MultiPart::mixed().singlepart(SinglePart::plain(o.text.clone())),
        Some(html) => {
            let alternative = MultiPart::alternative_plain_html(o.text.clone(), html.clone());
            let mut related = MultiPart::related().multipart(alternative);
            for p in &o.inline {
                related = related.singlepart(
                    Attachment::new_inline(p.name.clone())
                        .body(p.bytes.clone(), content_type(&p.content_type)?),
                );
            }
            MultiPart::mixed().multipart(related)
        }
    };
    let mut body = body;
    for p in &o.attachments {
        body = body.singlepart(
            Attachment::new(p.name.clone()).body(p.bytes.clone(), content_type(&p.content_type)?),
        );
    }
    let message = b.multipart(body).map_err(|e| fail(e.to_string()))?;
    let id = message
        .headers()
        .get_raw("Message-ID")
        .unwrap_or_default()
        .to_owned();
    Ok((message, id))
}

/// The [`Mailer`] adapter: SMTP from the user's own account, with its password from `secrets`.
pub struct SmtpMailer {
    pub secrets: Box<dyn Secrets>,
}

impl Mailer for SmtpMailer {
    fn send(&self, account: &EmailAccount, email: &Outgoing) -> Result<String> {
        deliver(account, self.secrets.as_ref(), email)
    }
}

/// Builds `email` and sends it through `account` with its saved password; returns its Message-ID.
pub fn deliver(account: &EmailAccount, secrets: &dyn Secrets, email: &Outgoing) -> Result<String> {
    let password = secrets.get(&super::secrets::key(account))?;
    if password.is_none() && account.security != "none" {
        return Err(fail(format!(
            "The account \"{}\" has no password saved on this computer: add it in Settings, Email.",
            account.name
        )));
    }
    let (message, id) = build(email)?;
    send(account, password.as_deref(), &message)?;
    Ok(id)
}

/// Sends `message` through `account`. Blocks until the server answers (30 s at most per step).
pub fn send(account: &EmailAccount, password: Option<&str>, message: &Message) -> Result<()> {
    let host = account.host.trim();
    let transport = match account.security.as_str() {
        "tls" => SmtpTransport::relay(host),
        "starttls" | "" => SmtpTransport::starttls_relay(host),
        "none" if LOCAL_HOSTS.contains(&host) => Ok(SmtpTransport::builder_dangerous(host)),
        "none" => {
            return Err(fail(
                "Sending without encryption is only for a server on this computer.",
            ));
        }
        other => return Err(fail(format!("Unknown security \"{other}\"."))),
    }
    .map_err(|e| fail(format!("Couldn't reach {host}: {e}")))?;
    let mut transport = transport
        // Introduces itself like Thunderbird's private setting: never this computer's name.
        .hello_name(ClientId::Ipv4(Ipv4Addr::LOCALHOST))
        .port(account.port)
        .timeout(Some(Duration::from_secs(30)));
    if let Some(p) = password.filter(|p| !p.is_empty()) {
        transport = transport.credentials(Credentials::new(
            account.username().to_owned(),
            p.to_owned(),
        ));
    }
    transport
        .build()
        .send(message)
        .map(|_| ())
        .map_err(|e| fail(explain(host, &e)))
}

/// The server's reason in words a person can act on. Never holds the password.
fn explain(host: &str, e: &lettre::transport::smtp::Error) -> String {
    let text = e.to_string();
    if e.is_permanent() && (text.contains("535") || text.contains("534") || text.contains("auth")) {
        return format!(
            "{host} didn't accept the user name and password. Many providers need an app password: see the account's help. ({text})"
        );
    }
    if e.is_permanent() {
        return format!("{host} refused the email: {text}");
    }
    format!("Couldn't send through {host}: {text}")
}
