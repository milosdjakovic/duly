//! Sending as an account signed in with Google or Microsoft (#6, MAIL-20 to MAIL-23): sign-in in
//! the browser (OAuth 2 with PKCE, the answer coming back to a port on this computer), a fresh
//! access token before each email, and the email itself sent through the Gmail API or Microsoft
//! Graph with send-only permission. The provider keeps what it sends in Sent.
//!
//! Client IDs: an account's own (its secret in the keychain), else Duly's, built in from the
//! `DULY_GOOGLE_CLIENT_ID`, `DULY_GOOGLE_CLIENT_SECRET` and `DULY_MICROSOFT_CLIENT_ID` the build
//! was made with. A debug build started with `AGENT_OAUTH=<base URL>` talks to a fake of the
//! providers there instead (e2e), with a client of its own, and opens no browser.
//!
//! Blocks: callers run it off the vault lock and the UI's thread, as for SMTP.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

use duly_core::email::fail;
use duly_core::email::secrets::{client_secret_key, key};
use duly_core::model::EmailAccount;
use duly_core::ports::Secrets;
use duly_core::vault::Result;

/// How long sign-in waits for the browser.
const WAIT: Duration = Duration::from_secs(5 * 60);

/// What a provider is, and where it answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    /// Send-only, plus the address signed in as, and (Microsoft) a token that lasts.
    pub scopes: &'static str,
    pub endpoints: Endpoints,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoints {
    pub auth: String,
    pub token: String,
    pub send: String,
    /// A fake for tests and e2e: no browser is opened, the sign-in page is fetched instead.
    pub fake: bool,
}

/// The provider `id` names, with its real endpoints, or a debug build's fake ones.
pub fn provider(id: &str) -> Result<Provider> {
    let mut p = real(id)?;
    #[cfg(debug_assertions)]
    if let Ok(base) = std::env::var("AGENT_OAUTH") {
        p.endpoints = fake(&base, id);
    }
    Ok(p)
}

fn real(id: &str) -> Result<Provider> {
    let e = |auth: &str, token: &str, send: &str| Endpoints {
        auth: auth.into(),
        token: token.into(),
        send: send.into(),
        fake: false,
    };
    match id {
        "google" => Ok(Provider {
            id: "google",
            label: "Google",
            scopes: "openid email https://www.googleapis.com/auth/gmail.send",
            endpoints: e(
                "https://accounts.google.com/o/oauth2/v2/auth",
                "https://oauth2.googleapis.com/token",
                "https://gmail.googleapis.com/upload/gmail/v1/users/me/messages/send?uploadType=media",
            ),
        }),
        "microsoft" => Ok(Provider {
            id: "microsoft",
            label: "Microsoft",
            scopes: "openid email offline_access https://graph.microsoft.com/Mail.Send",
            endpoints: e(
                "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
                "https://login.microsoftonline.com/common/oauth2/v2.0/token",
                "https://graph.microsoft.com/v1.0/me/sendMail",
            ),
        }),
        other => Err(fail(format!(
            "\"{other}\" can't sign in: an account signs in with Google or Microsoft."
        ))),
    }
}

/// The fake providers at `base`: `<base>/<id>/auth`, `/token` and `/send`.
pub fn fake(base: &str, id: &str) -> Endpoints {
    let base = base.trim_end_matches('/');
    Endpoints {
        auth: format!("{base}/{id}/auth"),
        token: format!("{base}/{id}/token"),
        send: format!("{base}/{id}/send"),
        fake: true,
    }
}

/// The OAuth client an account signs in through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub id: String,
    pub secret: Option<String>,
}

/// Duly's own client for `provider`, as the build was made: none when it was made without.
fn built_in(provider: &Provider) -> Option<Client> {
    let (id, secret) = match provider.id {
        "google" => (
            option_env!("DULY_GOOGLE_CLIENT_ID"),
            option_env!("DULY_GOOGLE_CLIENT_SECRET"),
        ),
        _ => (option_env!("DULY_MICROSOFT_CLIENT_ID"), None),
    };
    let id = id.filter(|i| !i.is_empty())?;
    Some(Client {
        id: id.to_owned(),
        secret: secret.filter(|s| !s.is_empty()).map(str::to_owned),
    })
}

/// The account's own client (`own`, its secret from the keychain), else Duly's.
pub fn client(provider: &Provider, own: Option<&str>, secrets: &dyn Secrets) -> Result<Client> {
    if let Some(id) = own.map(str::trim).filter(|i| !i.is_empty()) {
        return Ok(Client {
            id: id.to_owned(),
            secret: secrets.get(&client_secret_key(id))?,
        });
    }
    if provider.endpoints.fake {
        return Ok(Client {
            id: "duly-test-client".into(),
            secret: None,
        });
    }
    built_in(provider).ok_or_else(|| {
        fail(format!(
            "This copy of Duly has no {} client ID of its own: add yours to the account, under Your own client ID.",
            provider.label
        ))
    })
}

/// A PKCE pair: the verifier kept here, the challenge sent in the browser.
fn pkce() -> (String, String) {
    let verifier = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    Some(b) => {
                        out.push(b);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The sign-in page's address.
pub fn authorize_url(
    provider: &Provider,
    client: &Client,
    redirect: &str,
    state: &str,
    challenge: &str,
    hint: Option<&str>,
) -> String {
    let mut q = vec![
        ("client_id", client.id.as_str()),
        ("response_type", "code"),
        ("redirect_uri", redirect),
        ("scope", provider.scopes),
        ("state", state),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
    ];
    if provider.id == "google" {
        // A refresh token every time, so a second sign-in works too.
        q.push(("access_type", "offline"));
        q.push(("prompt", "consent"));
    } else {
        q.push(("prompt", "select_account"));
    }
    if let Some(h) = hint.filter(|h| !h.is_empty()) {
        q.push(("login_hint", h));
    }
    let query: Vec<String> = q
        .iter()
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    format!("{}?{}", provider.endpoints.auth, query.join("&"))
}

/// The code in the browser's answer `query`, checked against `state`, or why there is none.
pub fn code_from(query: &str, state: &str, provider: &Provider) -> Result<String> {
    let mut code = None;
    let mut got_state = None;
    let mut error = None;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        match k {
            "code" => code = Some(decode(v)),
            "state" => got_state = Some(decode(v)),
            "error" => error = Some(decode(v)),
            _ => {}
        }
    }
    if let Some(e) = error {
        return Err(fail(if e == "access_denied" {
            format!(
                "{} sign-in was cancelled: Duly wasn't allowed to send.",
                provider.label
            )
        } else {
            format!("{} sign-in didn't finish: {e}.", provider.label)
        }));
    }
    if got_state.as_deref() != Some(state) {
        return Err(fail(format!(
            "{} sign-in answered for another request: sign in again.",
            provider.label
        )));
    }
    code.filter(|c| !c.is_empty())
        .ok_or_else(|| fail(format!("{} sign-in sent no code.", provider.label)))
}

/// What a token request gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tokens {
    pub access: String,
    pub refresh: Option<String>,
    /// The address signed in as, from the ID token.
    pub email: Option<String>,
}

/// The address in an ID token: its `email`, else (Microsoft) `preferred_username`. The token
/// comes straight from the provider over TLS, so its signature isn't checked.
pub fn email_of(id_token: &str) -> Option<String> {
    let payload = id_token.split('.').nth(1)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')).ok()?;
    let claims: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    ["email", "preferred_username"]
        .iter()
        .filter_map(|k| claims.get(k).and_then(|v| v.as_str()))
        .find(|v| v.contains('@'))
        .map(|v| v.trim().to_lowercase())
}

fn agent() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(60)))
        .http_status_as_error(false)
        .tls_config(tls)
        .build()
        .into()
}

/// The provider's own words for what went wrong, from a JSON error answer.
fn reason(body: &str) -> String {
    let json: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
    let e = &json["error"];
    let text = json["error_description"]
        .as_str()
        .or_else(|| e["message"].as_str())
        .or_else(|| e.as_str())
        .unwrap_or(body);
    text.lines().next().unwrap_or_default().trim().to_owned()
}

fn token_request(provider: &Provider, client: &Client, form: &[(&str, &str)]) -> Result<Tokens> {
    let mut form = form.to_vec();
    form.push(("client_id", &client.id));
    if let Some(s) = &client.secret {
        form.push(("client_secret", s));
    }
    let mut answer = agent()
        .post(&provider.endpoints.token)
        .send_form(form)
        .map_err(|e| fail(format!("Couldn't reach {}: {e}", provider.label)))?;
    let status = answer.status().as_u16();
    let body = answer
        .body_mut()
        .read_to_string()
        .map_err(|e| fail(format!("{} answered unreadably: {e}", provider.label)))?;
    let json: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
    if status != 200 {
        if json["error"].as_str() == Some("invalid_grant") {
            return Err(fail(format!(
                "{} no longer accepts this account's sign-in: sign in again in Settings, Email. ({})",
                provider.label,
                reason(&body)
            )));
        }
        return Err(fail(format!(
            "{} refused the sign-in: {}",
            provider.label,
            reason(&body)
        )));
    }
    let access = json["access_token"]
        .as_str()
        .filter(|a| !a.is_empty())
        .ok_or_else(|| fail(format!("{} sent no access token.", provider.label)))?;
    Ok(Tokens {
        access: access.to_owned(),
        refresh: json["refresh_token"].as_str().map(str::to_owned),
        email: json["id_token"].as_str().and_then(email_of),
    })
}

/// A browser's request on the loopback port: its query, answered with a page saying what happened.
fn answer_browser(stream: TcpStream, ok: impl Fn(&str) -> bool) -> Option<String> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut first = String::new();
    reader.read_line(&mut first).ok()?;
    // The rest of the request's head.
    let mut line = String::new();
    while reader.read_line(&mut line).ok()? > 2 {
        line.clear();
    }
    let target = first.split_whitespace().nth(1)?.to_owned();
    let query = target.split_once('?').map(|(_, q)| q.to_owned())?;
    let page = if ok(&query) {
        "Signed in. You can close this tab and go back to Duly."
    } else {
        "Sign-in didn't finish. Go back to Duly to see why."
    };
    let body = format!(
        "<!doctype html><meta charset=utf-8><title>Duly</title>\
         <body style=\"font:16px system-ui;margin:3em\"><p>{page}</p></body>"
    );
    let mut stream = stream;
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    Some(query)
}

/// Who signed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedIn {
    pub email: String,
}

/// Signs in with `provider` in the browser (`open` shows the page) and keeps the refresh token in
/// `secrets` under the address signed in as. Gives up after five minutes, or when `cancel` is set.
pub fn sign_in(
    provider: &Provider,
    own_client: Option<&str>,
    hint: Option<&str>,
    secrets: &dyn Secrets,
    open: &dyn Fn(&str) -> Result<()>,
    cancel: &AtomicBool,
) -> Result<SignedIn> {
    let client = client(provider, own_client, secrets)?;
    // Both loopbacks on one port: a browser may take localhost for either.
    let v4 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .map_err(|e| fail(format!("Couldn't wait for the browser: {e}")))?;
    let port = v4.local_addr().map_err(|e| fail(e.to_string()))?.port();
    let v6 = TcpListener::bind(SocketAddr::from((Ipv6Addr::LOCALHOST, port))).ok();
    let host = if provider.id == "microsoft" {
        "localhost"
    } else {
        "127.0.0.1"
    };
    let redirect = format!("http://{host}:{port}");
    let state = uuid::Uuid::new_v4().simple().to_string();
    let (verifier, challenge) = pkce();
    let url = authorize_url(provider, &client, &redirect, &state, &challenge, hint);
    if provider.endpoints.fake {
        // The fake signs in at once and sends the browser back: follow it as a browser would.
        std::thread::spawn(move || {
            let _ = agent().get(&url).call();
        });
    } else {
        open(&url)?;
    }

    let listeners: Vec<&TcpListener> = std::iter::once(&v4).chain(v6.as_ref()).collect();
    for l in &listeners {
        l.set_nonblocking(true)
            .map_err(|e| fail(format!("Couldn't wait for the browser: {e}")))?;
    }
    let started = Instant::now();
    let query = loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(fail(format!("{} sign-in was cancelled.", provider.label)));
        }
        if started.elapsed() > WAIT {
            return Err(fail(format!(
                "{} sign-in took longer than five minutes: try again.",
                provider.label
            )));
        }
        let mut got = None;
        for l in &listeners {
            if let Ok((stream, _)) = l.accept() {
                let _ = stream.set_nonblocking(false);
                // A favicon or a stray request has no code or error: keep waiting.
                if let Some(q) = answer_browser(stream, |q| code_from(q, &state, provider).is_ok())
                    && (q.contains("code=") || q.contains("error="))
                {
                    got = Some(q);
                }
            }
        }
        match got {
            Some(q) => break q,
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    };
    let code = code_from(&query, &state, provider)?;
    let tokens = token_request(
        provider,
        &client,
        &[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &redirect),
            ("code_verifier", &verifier),
        ],
    )?;
    let email = tokens.email.ok_or_else(|| {
        fail(format!(
            "{} didn't say which address signed in.",
            provider.label
        ))
    })?;
    let refresh = tokens.refresh.ok_or_else(|| {
        fail(format!(
            "{} gave no lasting sign-in: try again, and allow Duly to keep access.",
            provider.label
        ))
    })?;
    let account = EmailAccount {
        provider: Some(provider.id.to_owned()),
        email: email.clone(),
        ..EmailAccount::default()
    };
    secrets.set(&key(&account), &refresh)?;
    Ok(SignedIn { email })
}

/// A fresh access token for `account`, from its refresh token. A provider that hands out a new
/// refresh token (Microsoft) has it kept.
pub fn access_token(
    provider: &Provider,
    account: &EmailAccount,
    secrets: &dyn Secrets,
) -> Result<String> {
    let entry = key(account);
    let refresh = secrets.get(&entry)?.ok_or_else(|| {
        fail(format!(
            "The account \"{}\" isn't signed in on this computer: sign in with {} in Settings, Email.",
            account.name, provider.label
        ))
    })?;
    let client = client(provider, account.client_id.as_deref(), secrets)?;
    let tokens = token_request(
        provider,
        &client,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", &refresh),
            ("scope", provider.scopes),
        ],
    )?;
    if let Some(new) = tokens.refresh.filter(|r| *r != refresh) {
        secrets.set(&entry, &new)?;
    }
    Ok(tokens.access)
}

/// Sends `message` (the email as built, Bcc kept) as `account`, through the provider.
pub fn send(account: &EmailAccount, secrets: &dyn Secrets, message: &[u8]) -> Result<()> {
    let provider = provider(account.provider.as_deref().unwrap_or_default())?;
    send_with(&provider, account, secrets, message)
}

pub fn send_with(
    provider: &Provider,
    account: &EmailAccount,
    secrets: &dyn Secrets,
    message: &[u8],
) -> Result<()> {
    let token = access_token(provider, account, secrets)?;
    let request = agent()
        .post(&provider.endpoints.send)
        .header("Authorization", &format!("Bearer {token}"));
    let sent = if provider.id == "google" {
        request
            .header("Content-Type", "message/rfc822")
            .send(message)
    } else {
        request
            .header("Content-Type", "text/plain")
            .send(STANDARD.encode(message).as_bytes())
    };
    let mut answer = sent.map_err(|e| fail(format!("Couldn't reach {}: {e}", provider.label)))?;
    let status = answer.status().as_u16();
    if (200..300).contains(&status) {
        return Ok(());
    }
    let body = answer.body_mut().read_to_string().unwrap_or_default();
    let service = if provider.id == "google" {
        "Gmail"
    } else {
        "Outlook"
    };
    if status == 401 || status == 403 {
        return Err(fail(format!(
            "{service} didn't let this account send: sign in again in Settings, Email. ({})",
            reason(&body)
        )));
    }
    Err(fail(format!(
        "{service} refused the email: {}",
        reason(&body)
    )))
}

#[cfg(test)]
mod tests;
