//! Tiny mail servers for tests: SMTP takes every email (or refuses recipients) and keeps it; IMAP
//! takes APPENDs into its folders and keeps them.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Default)]
pub struct Mail {
    pub from: String,
    pub to: Vec<String>,
    /// The AUTH line's argument, if the client signed in.
    pub auth: Option<String>,
    pub data: String,
    /// How the client introduced itself (its EHLO line).
    pub hello: String,
}

pub struct Server {
    pub port: u16,
    pub mails: Arc<Mutex<Vec<Mail>>>,
}

/// Listens on 127.0.0.1, on a free port. `refuse`: every recipient gets 550.
pub fn start(refuse: bool) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let mails = Arc::new(Mutex::new(Vec::new()));
    let kept = mails.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut out) = stream else { return };
            let mut lines = BufReader::new(out.try_clone().unwrap());
            let say = |out: &mut std::net::TcpStream, s: &str| {
                let _ = out.write_all(s.as_bytes());
            };
            say(&mut out, "220 test ESMTP\r\n");
            let mut mail = Mail::default();
            let mut auth = None;
            let mut hello = String::new();
            loop {
                let mut line = String::new();
                if lines.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let upper = line.to_uppercase();
                if upper.starts_with("EHLO") || upper.starts_with("HELO") {
                    hello = line.trim().to_owned();
                    say(
                        &mut out,
                        "250-test\r\n250-AUTH PLAIN LOGIN\r\n250 8BITMIME\r\n",
                    );
                } else if upper.starts_with("AUTH") {
                    auth = Some(line.trim().to_owned());
                    say(&mut out, "235 ok\r\n");
                } else if upper.starts_with("MAIL FROM") {
                    mail = Mail {
                        from: line.trim().to_owned(),
                        auth: auth.clone(),
                        hello: hello.clone(),
                        ..Mail::default()
                    };
                    say(&mut out, "250 ok\r\n");
                } else if upper.starts_with("RCPT TO") {
                    if refuse {
                        say(&mut out, "550 no such user\r\n");
                    } else {
                        mail.to.push(line.trim().to_owned());
                        say(&mut out, "250 ok\r\n");
                    }
                } else if upper.starts_with("DATA") {
                    say(&mut out, "354 go\r\n");
                    loop {
                        let mut l = String::new();
                        if lines.read_line(&mut l).unwrap_or(0) == 0 || l == ".\r\n" {
                            break;
                        }
                        mail.data.push_str(&l);
                    }
                    kept.lock().unwrap().push(std::mem::take(&mut mail));
                    say(&mut out, "250 queued\r\n");
                } else if upper.starts_with("QUIT") {
                    say(&mut out, "221 bye\r\n");
                    break;
                } else {
                    say(&mut out, "250 ok\r\n");
                }
            }
        }
    });
    Server { port, mails }
}

/// One message an IMAP client appended.
#[derive(Debug, Clone, Default)]
pub struct Appended {
    pub folder: String,
    pub flags: String,
    pub message: Vec<u8>,
    /// The LOGIN line, as the client sent it.
    pub login: String,
}

pub struct Imap {
    pub port: u16,
    pub appended: Arc<Mutex<Vec<Appended>>>,
}

/// An IMAP server on 127.0.0.1 with these folders (`(name, marked \Sent)`); `refuse_login`:
/// every LOGIN gets NO.
pub fn start_imap(folders: &[(&str, bool)], refuse_login: bool) -> Imap {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let appended = Arc::new(Mutex::new(Vec::new()));
    let kept = appended.clone();
    let folders: Vec<(String, bool)> = folders.iter().map(|(n, s)| ((*n).to_owned(), *s)).collect();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut out) = stream else { return };
            let mut input = BufReader::new(out.try_clone().unwrap());
            let say = |out: &mut std::net::TcpStream, s: &str| {
                let _ = out.write_all(s.as_bytes());
            };
            say(&mut out, "* OK test IMAP ready\r\n");
            let mut login = String::new();
            loop {
                let mut line = String::new();
                if input.read_line(&mut line).unwrap_or(0) == 0 {
                    break;
                }
                let line = line.trim_end().to_owned();
                let (tag, rest) = line.split_once(' ').unwrap_or((&line, ""));
                let upper = rest.to_uppercase();
                if upper.starts_with("LOGIN") {
                    login = line.clone();
                    if refuse_login {
                        say(
                            &mut out,
                            &format!("{tag} NO [AUTHENTICATIONFAILED] Invalid credentials\r\n"),
                        );
                    } else {
                        say(&mut out, &format!("{tag} OK signed in\r\n"));
                    }
                } else if upper.starts_with("LIST") {
                    for (name, sent) in &folders {
                        let flags = if *sent {
                            "\\HasNoChildren \\Sent"
                        } else {
                            "\\HasNoChildren"
                        };
                        say(&mut out, &format!("* LIST ({flags}) \"/\" \"{name}\"\r\n"));
                    }
                    say(&mut out, &format!("{tag} OK listed\r\n"));
                } else if upper.starts_with("APPEND") {
                    // APPEND "folder" (flags) {n}
                    let args = &rest["APPEND ".len()..];
                    let folder = args.split('"').nth(1).unwrap_or("").to_owned();
                    let flags = args.split(['(', ')']).nth(1).unwrap_or("").to_owned();
                    let n: usize = args
                        .rsplit('{')
                        .next()
                        .and_then(|x| x.trim_end_matches('}').parse().ok())
                        .unwrap_or(0);
                    if !folders.iter().any(|(f, _)| *f == folder) {
                        say(
                            &mut out,
                            &format!("{tag} NO [TRYCREATE] No such folder\r\n"),
                        );
                        continue;
                    }
                    say(&mut out, "+ go ahead\r\n");
                    let mut message = vec![0u8; n];
                    std::io::Read::read_exact(&mut input, &mut message).unwrap();
                    let mut end = String::new();
                    let _ = input.read_line(&mut end);
                    kept.lock().unwrap().push(Appended {
                        folder,
                        flags,
                        message,
                        login: login.clone(),
                    });
                    say(&mut out, &format!("{tag} OK appended\r\n"));
                } else if upper.starts_with("LOGOUT") {
                    say(&mut out, "* BYE\r\n");
                    say(&mut out, &format!("{tag} OK bye\r\n"));
                    break;
                } else {
                    say(&mut out, &format!("{tag} BAD unknown\r\n"));
                }
            }
        }
    });
    Imap { port, appended }
}
