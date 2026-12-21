use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use super::*;

/// Secrets in memory.
#[derive(Default)]
struct Memory(Mutex<BTreeMap<String, String>>);

impl Secrets for Memory {
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }
    fn set(&self, key: &str, secret: &str) -> Result<()> {
        self.0.lock().unwrap().insert(key.into(), secret.into());
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<()> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
}

/// One request the fake saw.
#[derive(Debug, Clone)]
struct Seen {
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    fn form(&self) -> BTreeMap<String, String> {
        String::from_utf8_lossy(&self.body)
            .split('&')
            .filter_map(|p| p.split_once('='))
            .map(|(k, v)| (k.to_owned(), decode(v)))
            .collect()
    }
}

/// A fake Google and Microsoft: signs in at once as `email`, hands out tokens, takes email.
struct Fake {
    base: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

fn jwt(email: &str) -> String {
    let claims = format!("{{\"preferred_username\":\"{email}\",\"email\":\"{email}\"}}");
    format!("e30.{}.sig", URL_SAFE_NO_PAD.encode(claims))
}

fn query(path: &str) -> BTreeMap<String, String> {
    path.split_once('?')
        .map(|(_, q)| q)
        .unwrap_or_default()
        .split('&')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.to_owned(), decode(v)))
        .collect()
}

impl Fake {
    fn start(email: &'static str) -> Fake {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let challenge = Arc::new(Mutex::new(String::new()));
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).is_err() {
                    continue;
                }
                let path = first.split_whitespace().nth(1).unwrap_or("").to_owned();
                let mut headers = Vec::new();
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    let line = line.trim_end();
                    if line.is_empty() {
                        break;
                    }
                    if let Some((k, v)) = line.split_once(':') {
                        headers.push((k.trim().to_owned(), v.trim().to_owned()));
                    }
                }
                let length = headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                    .and_then(|(_, v)| v.parse().ok())
                    .unwrap_or(0);
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let req = Seen {
                    path: path.clone(),
                    headers,
                    body,
                };
                log.lock().unwrap().push(req.clone());
                let route = path.split('?').next().unwrap_or("").to_owned();
                let ms = route.starts_with("/microsoft");
                let (status, extra, text) = if route.ends_with("/auth") {
                    let q = query(&path);
                    *challenge.lock().unwrap() = q["code_challenge"].clone();
                    let to = format!("{}?code=the-code&state={}", q["redirect_uri"], q["state"]);
                    (302, format!("Location: {to}\r\n"), String::new())
                } else if route.ends_with("/token") {
                    let f = req.form();
                    match f["grant_type"].as_str() {
                        "authorization_code" => {
                            let sent = URL_SAFE_NO_PAD
                                .encode(Sha256::digest(f["code_verifier"].as_bytes()));
                            if f["code"] == "the-code" && sent == *challenge.lock().unwrap() {
                                (
                                    200,
                                    String::new(),
                                    format!(
                                        "{{\"access_token\":\"at-1\",\"refresh_token\":\"rt-1\",\"id_token\":\"{}\"}}",
                                        jwt(email)
                                    ),
                                )
                            } else {
                                (400, String::new(), "{\"error\":\"invalid_grant\",\"error_description\":\"bad code or verifier\"}".into())
                            }
                        }
                        _ if f["refresh_token"] == "revoked" => (
                            400,
                            String::new(),
                            "{\"error\":\"invalid_grant\",\"error_description\":\"Token has been expired or revoked.\"}".into(),
                        ),
                        _ if ms => (
                            200,
                            String::new(),
                            "{\"access_token\":\"at-2\",\"refresh_token\":\"rt-2\"}".into(),
                        ),
                        _ => (200, String::new(), "{\"access_token\":\"at-2\"}".into()),
                    }
                } else if route.ends_with("/send") {
                    if req.header("authorization") == Some("Bearer at-2") {
                        (if ms { 202 } else { 200 }, String::new(), "{}".into())
                    } else {
                        (
                            401,
                            String::new(),
                            "{\"error\":{\"message\":\"Request had invalid authentication credentials.\"}}".into(),
                        )
                    }
                } else {
                    (404, String::new(), String::new())
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\n{extra}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
            }
        });
        Fake { base, seen }
    }

    fn provider(&self, id: &str) -> Provider {
        Provider {
            endpoints: fake(&self.base, id),
            ..real(id).unwrap()
        }
    }

    fn last(&self, route: &str) -> Seen {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find(|s| s.path.split('?').next() == Some(route))
            .cloned()
            .unwrap_or_else(|| panic!("no request to {route}"))
    }
}

fn account(provider: &str, email: &str) -> EmailAccount {
    EmailAccount {
        name: "Work".into(),
        email: email.into(),
        provider: Some(provider.into()),
        ..EmailAccount::default()
    }
}

const MESSAGE: &[u8] = b"From: me@gmail.com\r\nTo: a@example.com\r\nBcc: b@example.com\r\nSubject: Hi\r\n\r\nHello\r\n";

// scenario: MAIL-20
#[test]
fn signing_in_keeps_a_lasting_token_under_the_address_signed_in_as() {
    let fake = Fake::start("me@gmail.com");
    let secrets = Memory::default();
    let google = fake.provider("google");
    let done = sign_in(
        &google,
        None,
        None,
        &secrets,
        &|_| panic!("no browser for a fake"),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(done.email, "me@gmail.com");
    assert_eq!(
        secrets.get("google:me@gmail.com").unwrap().as_deref(),
        Some("rt-1")
    );
    // Send-only, PKCE, and a refresh token each time.
    let auth = query(&fake.last("/google/auth").path);
    assert_eq!(
        auth["scope"],
        "openid email https://www.googleapis.com/auth/gmail.send"
    );
    assert_eq!(
        (
            auth["code_challenge_method"].as_str(),
            auth["access_type"].as_str()
        ),
        ("S256", "offline")
    );
    assert!(auth["redirect_uri"].starts_with("http://127.0.0.1:"));

    // Microsoft comes back to localhost, and keeps its token too.
    let fake = Fake::start("me@outlook.com");
    let ms = fake.provider("microsoft");
    sign_in(
        &ms,
        None,
        Some("me@outlook.com"),
        &secrets,
        &|_| unreachable!(),
        &AtomicBool::new(false),
    )
    .unwrap();
    let auth = query(&fake.last("/microsoft/auth").path);
    assert!(
        auth["scope"].contains("Mail.Send") && auth["scope"].contains("offline_access"),
        "{auth:?}"
    );
    assert!(auth["redirect_uri"].starts_with("http://localhost:"));
    assert_eq!(auth["login_hint"], "me@outlook.com");
    assert_eq!(
        secrets.get("microsoft:me@outlook.com").unwrap().as_deref(),
        Some("rt-1")
    );
}

// scenario: MAIL-20
#[test]
fn a_sign_in_turned_down_or_from_another_request_says_so() {
    let google = real("google").unwrap();
    let e = code_from("error=access_denied&state=s", "s", &google).unwrap_err();
    assert!(e.to_string().contains("cancelled"), "{e}");
    let e = code_from("code=c&state=other", "s", &google).unwrap_err();
    assert!(e.to_string().contains("another request"), "{e}");
    assert_eq!(
        code_from("code=4%2F0Ab&state=s", "s", &google).unwrap(),
        "4/0Ab"
    );
    let cancelled = AtomicBool::new(true);
    let secrets = Memory::default();
    let e = sign_in(
        &google,
        Some("mine"),
        None,
        &secrets,
        &|_| Ok(()),
        &cancelled,
    )
    .unwrap_err();
    assert!(e.to_string().contains("cancelled"), "{e}");
}

// scenario: MAIL-21
#[test]
fn an_email_goes_through_gmail_or_outlook_as_it_was_built() {
    let fake = Fake::start("me@gmail.com");
    let secrets = Memory::default();
    secrets.set("google:me@gmail.com", "rt-1").unwrap();
    let google = fake.provider("google");
    send_with(
        &google,
        &account("google", "me@gmail.com"),
        &secrets,
        MESSAGE,
    )
    .unwrap();
    let sent = fake.last("/google/send");
    assert_eq!(sent.body, MESSAGE);
    assert_eq!(sent.header("content-type"), Some("message/rfc822"));
    let refresh = fake.last("/google/token").form();
    assert_eq!(
        (
            refresh["grant_type"].as_str(),
            refresh["refresh_token"].as_str()
        ),
        ("refresh_token", "rt-1")
    );

    // Outlook takes it in base64, and hands out a new refresh token, which is kept.
    let fake = Fake::start("me@outlook.com");
    secrets.set("microsoft:me@outlook.com", "rt-1").unwrap();
    let ms = fake.provider("microsoft");
    send_with(
        &ms,
        &account("microsoft", "me@outlook.com"),
        &secrets,
        MESSAGE,
    )
    .unwrap();
    let sent = fake.last("/microsoft/send");
    assert_eq!(STANDARD.decode(&sent.body).unwrap(), MESSAGE);
    assert_eq!(
        secrets.get("microsoft:me@outlook.com").unwrap().as_deref(),
        Some("rt-2")
    );

    // The message keeps its Bcc for them, as they have no envelope.
    let email = duly_core::email::outgoing::Outgoing {
        from: "me@gmail.com".into(),
        to: vec!["a@example.com".into()],
        bcc: vec!["b@example.com".into()],
        subject: "Hi".into(),
        text: "Hello".into(),
        ..Default::default()
    };
    let (built, _) = crate::smtp::build_as(&email, true).unwrap();
    let text = String::from_utf8(built.formatted()).unwrap();
    assert!(text.contains("Bcc: b@example.com"), "{text}");
    let (smtp, _) = crate::smtp::build(&email).unwrap();
    assert!(
        !String::from_utf8(smtp.formatted())
            .unwrap()
            .contains("Bcc:")
    );
}

// scenario: MAIL-22
#[test]
fn a_sign_in_that_stopped_working_asks_to_sign_in_again() {
    let fake = Fake::start("me@gmail.com");
    let google = fake.provider("google");
    let secrets = Memory::default();
    let me = account("google", "me@gmail.com");
    let e = send_with(&google, &me, &secrets, MESSAGE).unwrap_err();
    assert!(e.to_string().contains("isn't signed in"), "{e}");
    secrets.set("google:me@gmail.com", "revoked").unwrap();
    let e = send_with(&google, &me, &secrets, MESSAGE).unwrap_err();
    assert!(e.to_string().contains("sign in again"), "{e}");
    assert!(e.to_string().contains("expired or revoked"), "{e}");
    assert!(
        !fake
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|s| s.path.ends_with("/send")),
        "nothing sent"
    );
}

// scenario: MAIL-23
#[test]
fn an_accounts_own_client_is_used_with_its_secret() {
    let fake = Fake::start("me@gmail.com");
    let google = fake.provider("google");
    let secrets = Memory::default();
    secrets.set("google:me@gmail.com", "rt-1").unwrap();
    secrets
        .set("client-secret:123.apps.googleusercontent.com", "GOCSPX-x")
        .unwrap();
    let mine = EmailAccount {
        client_id: Some("123.apps.googleusercontent.com".into()),
        ..account("google", "me@gmail.com")
    };
    send_with(&google, &mine, &secrets, MESSAGE).unwrap();
    let form = fake.last("/google/token").form();
    assert_eq!(
        (form["client_id"].as_str(), form["client_secret"].as_str()),
        ("123.apps.googleusercontent.com", "GOCSPX-x")
    );
    // Without one, Duly's own, which a build made without it doesn't have.
    let real_google = real("google").unwrap();
    match client(&real_google, None, &secrets) {
        Ok(c) => assert!(option_env!("DULY_GOOGLE_CLIENT_ID").is_some(), "{c:?}"),
        Err(e) => assert!(e.to_string().contains("Your own client ID"), "{e}"),
    }
}
