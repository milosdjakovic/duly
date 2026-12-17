use std::fs;

use super::invoice::{self, EmailMessage};
use super::outgoing::Part;
use super::secrets::Memory;
use crate::pdf::tests::{day, draft, sample};
use crate::ports::Mailer;
use crate::testing::Mailbox;

fn put(path: &std::path::Path, text: &str) {
    fs::write(path, text).unwrap(); // allow-direct-write
}

fn pdf() -> Part {
    Part {
        name: "as-38-2026.pdf".into(),
        content_type: "application/pdf".into(),
        bytes: b"%PDF-1.7 test".to_vec(),
    }
}

fn add_account(dir: &std::path::Path, extra: &str) {
    let p = dir.join("vault.toml");
    let text = fs::read_to_string(&p).unwrap()
        + &format!(
            "\n[[email_accounts]]\nid = \"work\"\nname = \"Work\"\nemail = \"billing@example.com\"\nhost = \"127.0.0.1\"\nport = 2525\nsecurity = \"none\"\n{extra}"
        );
    fs::write(p, text).unwrap(); // allow-direct-write
}

// scenario: MAIL-03
#[test]
fn the_email_is_filled_in_from_the_default_template() {
    let (dir, vault) = sample();
    add_account(dir.path(), "");
    let file = draft(&vault);
    let e = invoice::compose(&vault, &Memory::default(), &file.invoice, day("2026-12-08")).unwrap();
    assert_eq!(e.to, ["accounts@example.co.uk"]);
    assert_eq!(e.subject, "Invoice AS-38/2026 from ACME STUDIO DOO");
    assert!(
        e.body
            .contains("invoice AS-38/2026 for 3,700.00 EUR, due on 29/12/2026"),
        "{}",
        e.body
    );
    assert_eq!(e.template, "default");
    assert!(e.warnings.is_empty(), "{:?}", e.warnings);
    let account = e.account.unwrap();
    assert_eq!(account.id, "work");
    assert!(account.has_password, "a local server needs none");

    // No account: still an email, to prepare by hand.
    let (_d, vault) = sample();
    let e = invoice::compose(
        &vault,
        &Memory::default(),
        &draft(&vault).invoice,
        day("2026-12-08"),
    )
    .unwrap();
    assert!(e.account.is_none());
}

// scenario: MAIL-04
#[test]
fn my_own_template_wins_and_a_client_can_name_another() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    fs::create_dir_all(dir.path().join("templates/email")).unwrap();
    fs::write( // allow-direct-write
        dir.path().join("templates/email/default.md"),
        "+++\nsubject = \"Rechnung {{invoice.number}}\"\n+++\nHallo {{client.name}}, {{client.custom.po}}.\n",
    )
    .unwrap(); // allow-direct-write
    let compose = |v: &crate::vault::Vault| {
        invoice::compose(v, &Memory::default(), &file.invoice, day("2026-12-08")).unwrap()
    };
    let e = compose(&vault);
    assert_eq!(e.subject, "Rechnung AS-38/2026");
    assert_eq!(e.body, "Hallo EXAMPLE TECHNOLOGIES LTD, .");
    assert_eq!(
        e.warnings,
        ["{{client.custom.po}} has no value for this invoice"]
    );

    put(
        &dir.path().join("templates/email/weekly.md"),
        "+++\nsubject = \"Week\"\n+++\nThis week.\n",
    );
    let client = dir.path().join("clients/example-tech.toml");
    let text = fs::read_to_string(&client).unwrap() + "\n[email]\ntemplate = \"weekly\"\n";
    fs::write(&client, text).unwrap(); // allow-direct-write
    let e = compose(&vault);
    assert_eq!(
        (e.subject.as_str(), e.template.as_str()),
        ("Week", "weekly")
    );

    // A mistake says which file.
    put(
        &dir.path().join("templates/email/weekly.md"),
        "Subject: x\n\nHi",
    );
    let err =
        invoice::compose(&vault, &Memory::default(), &file.invoice, day("2026-12-08")).unwrap_err();
    assert!(
        err.to_string().contains("templates/email/weekly.md"),
        "{err}"
    );
    assert!(err.to_string().contains("mistake"), "{err}");
}

// scenario: MAIL-09
#[test]
fn values_and_html_in_the_message_stay_text() {
    let (dir, vault) = sample();
    add_account(dir.path(), "");
    let file = draft(&vault);
    let account = crate::email::accounts::find(&vault, "work").unwrap();
    let message = EmailMessage {
        to: vec!["accounts@example.co.uk".into()],
        cc: vec![],
        bcc: vec![],
        subject: "Invoice".into(),
        body: "Hello <b>Acme</b> & Co <script>alert(1)</script>\n\n**Thanks**".into(),
    };
    let o = invoice::outgoing(&vault, &file.invoice, &account, &message, vec![pdf()]).unwrap();
    let html = o.html.unwrap();
    assert!(
        html.contains("Hello &lt;b&gt;Acme&lt;/b&gt; &amp; Co &lt;script&gt;"),
        "{html}"
    );
    assert!(!html.contains("<script>") && html.contains("<strong>Thanks</strong>"));
    assert!(o.text.starts_with("Hello <b>Acme</b> & Co"));
    let preview = invoice::preview(&vault, &file.invoice, &message.body).unwrap();
    assert!(!preview.contains("<b>Acme"));
}

// scenario: MAIL-10
#[test]
fn the_logo_and_signature_are_inside_the_email() {
    let (dir, vault) = sample();
    add_account(dir.path(), "bcc_self = true\n");
    let png = b"\x89PNG\r\n\x1a\n fake".to_vec();
    let folder = dir.path().join("identities/acme-studio");
    fs::write(folder.join("logo.png"), &png).unwrap(); // allow-direct-write
    fs::write(folder.join("sig.jpg"), b"\xff\xd8\xff fake").unwrap(); // allow-direct-write
    fs::write(folder.join("logo.svg"), "<svg/>").unwrap(); // allow-direct-write
    let company = folder.join("identity.toml");
    let text = fs::read_to_string(&company).unwrap().replacen(
        "display_name = \"Acme Studio\"",
        "display_name = \"Acme Studio\"\nlogo = \"logo.png\"\nsignature = \"sig.jpg\"\nsignature_text = \"Jane Doe\\nAcme Studio\"",
        1,
    );
    fs::write(&company, text).unwrap(); // allow-direct-write
    let file = draft(&vault);
    let account = crate::email::accounts::find(&vault, "work").unwrap();
    let message = EmailMessage {
        to: vec!["accounts@example.co.uk".into()],
        cc: vec!["boss@example.co.uk".into()],
        bcc: vec![],
        subject: "Invoice AS-38/2026".into(),
        body: "Hello".into(),
    };
    let o = invoice::outgoing(&vault, &file.invoice, &account, &message, vec![pdf()]).unwrap();
    let html = o.html.clone().unwrap();
    assert!(
        html.contains("src=\"cid:logo\"") && html.contains("src=\"cid:signature\""),
        "{html}"
    );
    assert!(html.contains("Jane Doe<br />\nAcme Studio"), "{html}");
    assert!(o.text.contains("Hello\n\nJane Doe\nAcme Studio"));
    let names: Vec<_> = o
        .inline
        .iter()
        .map(|p| (p.name.as_str(), p.content_type.as_str()))
        .collect();
    assert_eq!(names, [("logo", "image/png"), ("signature", "image/jpeg")]);
    assert_eq!(o.from, "\"Acme Studio\" <billing@example.com>");

    // scenario: MAIL-07
    assert_eq!(o.bcc, ["billing@example.com"], "a copy to myself");

    // How these become headers and parts is the SMTP adapter's (its tests).
    assert_eq!(o.cc, ["boss@example.co.uk"]);
    assert_eq!(o.attachments[0].name, "as-38-2026.pdf");

    // An SVG logo isn't shown by mail apps: left out, the email still goes.
    let text = fs::read_to_string(&company)
        .unwrap()
        .replace("logo = \"logo.png\"", "logo = \"logo.svg\"");
    fs::write(&company, text).unwrap(); // allow-direct-write
    let o = invoice::outgoing(&vault, &file.invoice, &account, &message, vec![pdf()]).unwrap();
    assert_eq!(o.inline.len(), 1);
}

// scenario: MAIL-15
#[test]
fn the_signature_is_markdown_and_places_the_images() {
    let (dir, vault) = sample();
    add_account(dir.path(), "");
    let folder = dir.path().join("identities/acme-studio");
    fs::write(folder.join("logo.png"), b"\x89PNG\r\n\x1a\n fake").unwrap(); // allow-direct-write
    fs::write(folder.join("sig.jpg"), b"\xff\xd8\xff fake").unwrap(); // allow-direct-write
    let company = folder.join("identity.toml");
    let original = fs::read_to_string(&company).unwrap();
    let with = |signature: &str| {
        let line = format!(
            "display_name = \"Acme Studio\"\nlogo = \"logo.png\"\nsignature = \"sig.jpg\"\nsignature_text = {}",
            toml::Value::String(signature.into())
        );
        let text = original.replacen("display_name = \"Acme Studio\"", &line, 1);
        fs::write(&company, text).unwrap(); // allow-direct-write
    };
    let file = draft(&vault);
    let account = crate::email::accounts::find(&vault, "work").unwrap();
    let message = EmailMessage {
        to: vec!["accounts@example.co.uk".into()],
        cc: vec![],
        bcc: vec![],
        subject: "Invoice".into(),
        body: "Hello".into(),
    };
    let send =
        || invoice::outgoing(&vault, &file.invoice, &account, &message, vec![pdf()]).unwrap();

    // The logo where the signature puts it, not at the top; the signature image at its place too.
    with("**Jane Doe**\n{{logo}}\n[example.com](https://example.com)\n{{signature_image}}");
    let o = send();
    let html = o.html.unwrap();
    let hello = html.find("Hello").unwrap();
    let logo = html.find("src=\"cid:logo\"").unwrap();
    assert!(
        logo > hello,
        "the logo is in the signature, after the message: {html}"
    );
    assert_eq!(html.matches("cid:logo").count(), 1, "once: {html}");
    assert!(html.contains("<strong>Jane Doe</strong>"), "{html}");
    assert!(
        html.contains("<a href=\"https://example.com\">example.com</a>"),
        "{html}"
    );
    assert!(html.find("cid:signature").unwrap() > html.find("example.com</a>").unwrap());
    assert_eq!(html.matches("cid:signature").count(), 1, "{html}");
    assert!(!html.contains("{{"), "{html}");
    assert!(
        o.text
            .contains("Hello\n\n**Jane Doe**\n[example.com](https://example.com)\n"),
        "{}",
        o.text
    );
    assert!(!o.text.contains("{{"));
    assert_eq!(o.inline.len(), 2);

    // Without the tokens, as before: the logo on top, the signature image under the text.
    with("Jane Doe");
    let html = send().html.unwrap();
    assert!(html.find("cid:logo").unwrap() < html.find("Hello").unwrap());
    assert!(html.find("cid:signature").unwrap() > html.find("Jane Doe").unwrap());

    // Raw HTML in a signature stays text.
    with("Jane <b>Doe</b>");
    assert!(send().html.unwrap().contains("Jane &lt;b&gt;Doe&lt;/b&gt;"));
}

/// What the command does: prepare, send through the server, record (or not sent).
fn send_email(
    mailer: &dyn Mailer,
    vault: &crate::vault::Vault,
    dir: &std::path::Path,
    file: &crate::invoices::InvoiceFile,
    expected: Option<&str>,
    message: &EmailMessage,
) -> crate::invoices::IssueResult {
    use super::send::{self, Prepared};
    let secrets = Memory::default();
    let ready = match send::prepare(
        vault,
        dir,
        &secrets,
        &file.path,
        &file.revision,
        None,
        expected,
        message,
        crate::pdf::tests::NOW,
        day("2026-12-08"),
    )
    .unwrap()
    {
        Prepared::Go(r) => r,
        Prepared::Stop(s) => return s,
    };
    match super::deliver(mailer, &ready.account, &ready.email) {
        Ok(d) => send::record(
            vault,
            &ready,
            &d.id,
            crate::pdf::tests::NOW,
            day("2026-12-08"),
        )
        .map(|r| send::with_copy(r, d.copy_problem))
        .unwrap(),
        Err(e) => send::not_sent(vault, &ready.path, day("2026-12-08"), e.to_string()).unwrap(),
    }
}

fn local_account(dir: &std::path::Path, port: u16) {
    let p = dir.join("vault.toml");
    let text = fs::read_to_string(&p).unwrap()
        + &format!(
            "\n[[email_accounts]]\nid = \"work\"\nname = \"Work\"\nemail = \"billing@example.com\"\nhost = \"127.0.0.1\"\nport = {port}\nsecurity = \"none\"\n"
        );
    fs::write(p, text).unwrap(); // allow-direct-write
}

fn message() -> EmailMessage {
    EmailMessage {
        to: vec!["accounts@example.co.uk".into()],
        cc: vec!["boss@example.co.uk".into()],
        bcc: vec![],
        subject: "Invoice AS-38/2026".into(),
        body: "Hello".into(),
    }
}

// scenario: MAIL-05
#[test]
fn send_email_numbers_saves_the_pdf_emails_it_and_records_it() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let file = draft(&vault);
    let crate::invoices::IssueResult::Issued { file: sent } = send_email(
        &server,
        &vault,
        dir.path(),
        &file,
        Some("AS-38/2026"),
        &EmailMessage {
            bcc: vec!["audit@example.co.uk".into()],
            ..message()
        },
    ) else {
        panic!("not sent");
    };
    assert_eq!(sent.invoice.status, "sent");
    let events: Vec<_> = sent
        .invoice
        .history
        .iter()
        .map(|h| h.event.as_str())
        .collect();
    assert_eq!(
        &events[events.len() - 3..],
        ["pdf_saved", "emailed", "sent"]
    );
    let emailed = sent
        .invoice
        .history
        .iter()
        .find(|h| h.event == "emailed")
        .unwrap();
    let detail = emailed.detail.as_deref().unwrap();
    assert!(
        detail.starts_with(
            "To accounts@example.co.uk; Cc boss@example.co.uk; Bcc audit@example.co.uk; Message-ID <"
        ),
        "{detail}"
    );

    // What went to the mailer; how it goes over the wire (greeting, Message-ID at the sender's
    // domain, a Bcc only in the envelope) is the SMTP adapter's, in its own tests.
    let mails = server.emails();
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].to, ["accounts@example.co.uk"]);
    assert_eq!(mails[0].cc, ["boss@example.co.uk"]);
    assert!(detail.ends_with("@example.com>"), "{detail}");
    // scenario: MAIL-07
    assert_eq!(mails[0].bcc, ["audit@example.co.uk"]);
    assert!(
        mails[0].from.contains("billing@example.com"),
        "{}",
        mails[0].from
    );
    assert_eq!(mails[0].attachments[0].name, "as-38-2026.pdf");
    let saved = fs::read(dir.path().join("output/acme-studio/2026/as-38-2026.pdf")).unwrap();
    assert!(saved.starts_with(b"%PDF-"));
    assert!(
        mails[0].html.is_some() && !mails[0].text.is_empty(),
        "HTML and plain text"
    );
}

/// The local account, saving copies to Sent.
fn saving_copies(dir: &std::path::Path) {
    local_account(dir, 2525);
    let p = dir.join("vault.toml");
    let text = fs::read_to_string(&p).unwrap() + "save_to_sent = true\n";
    fs::write(p, text).unwrap(); // allow-direct-write
}

// scenario: MAIL-17
#[test]
fn an_account_that_saves_copies_puts_the_email_as_it_went_in_sent() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    saving_copies(dir.path());
    let file = draft(&vault);
    let crate::invoices::IssueResult::Issued { file: sent } = send_email(
        &server,
        &vault,
        dir.path(),
        &file,
        Some("AS-38/2026"),
        &message(),
    ) else {
        panic!("not sent");
    };
    let copies = server.copies.lock().unwrap().clone();
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].0, "work");
    let copy = String::from_utf8(copies[0].1.clone()).unwrap();
    let emailed = sent
        .invoice
        .history
        .iter()
        .find(|h| h.event == "emailed")
        .unwrap();
    let id = emailed
        .detail
        .as_deref()
        .unwrap()
        .rsplit("Message-ID ")
        .next()
        .unwrap();
    assert!(
        copy.contains(&format!("Message-ID: {id}")),
        "the same email: {copy}"
    );

    // Without the setting, no copy.
    let quiet = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let file = draft(&vault);
    send_email(
        &quiet,
        &vault,
        dir.path(),
        &file,
        Some("AS-38/2026"),
        &message(),
    );
    assert_eq!(quiet.emails().len(), 1);
    assert!(quiet.copies.lock().unwrap().is_empty());
}

// scenario: MAIL-18
#[test]
fn a_copy_that_didnt_save_leaves_the_invoice_sent_and_says_why() {
    let server = Mailbox {
        refuse_copy: true,
        ..Mailbox::default()
    };
    let (dir, vault) = sample();
    saving_copies(dir.path());
    let file = draft(&vault);
    let crate::invoices::IssueResult::SentNoCopy {
        file: sent,
        message: why,
    } = send_email(
        &server,
        &vault,
        dir.path(),
        &file,
        Some("AS-38/2026"),
        &message(),
    )
    else {
        panic!("expected sent without a copy");
    };
    assert_eq!(sent.invoice.status, "sent");
    assert!(
        why.starts_with("The email went, but its copy wasn't saved to Sent:"),
        "{why}"
    );
    assert!(why.contains("Invalid credentials"), "{why}");
}

// scenario: MAIL-06
#[test]
fn a_refused_email_leaves_it_not_sent_and_send_tries_again() {
    let refusing = Mailbox::refusing();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let file = draft(&vault);
    let crate::invoices::IssueResult::NotSent {
        file: kept,
        message: why,
    } = send_email(
        &refusing,
        &vault,
        dir.path(),
        &file,
        Some("AS-38/2026"),
        &message(),
    )
    else {
        panic!("not reported as not sent");
    };
    assert!(why.contains("550"), "{why}");
    assert_eq!(kept.invoice.status, "issued");
    assert_eq!(kept.invoice.number.as_deref(), Some("AS-38/2026"));

    // The server takes it now: the same invoice goes, its own PDF replaced, not doubled.
    let server = Mailbox::default();
    let again = send_email(
        &server,
        &vault,
        dir.path(),
        &kept,
        Some("AS-38/2026"),
        &message(),
    );
    assert!(
        matches!(again, crate::invoices::IssueResult::Issued { .. }),
        "{again:?}"
    );
    let pdfs = fs::read_dir(dir.path().join("output/acme-studio/2026"))
        .unwrap()
        .count();
    assert_eq!(pdfs, 1);
    assert_eq!(server.emails().len(), 1);
}

#[test]
fn nothing_is_numbered_when_the_email_cant_go() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    let secrets = Memory::default();
    let prepare = |m: &EmailMessage| {
        super::send::prepare(
            &vault,
            dir.path(),
            &secrets,
            &file.path,
            &file.revision,
            None,
            Some("AS-38/2026"),
            m,
            crate::pdf::tests::NOW,
            day("2026-12-08"),
        )
    };
    // No account yet.
    let e = prepare(&message()).err().unwrap().to_string();
    assert!(e.contains("no email account"), "{e}");
    // An account, but a bad address.
    local_account(dir.path(), 25);
    // A name the mail library refuses too, pasted from a mail client: refused before a number.
    for to in [
        "nobody",
        "Jane (Work) <jane@example.com>",
        "\"\"@example.com",
    ] {
        let bad = EmailMessage {
            to: vec![to.into()],
            ..message()
        };
        assert!(
            prepare(&bad)
                .err()
                .unwrap()
                .to_string()
                .contains("isn't an email address"),
            "{to}"
        );
    }
    let still = crate::invoices::load(&vault, &file.path, day("2026-12-08")).unwrap();
    assert!(still.invoice.is_draft(), "no number given");

    // The email was written with another number: numbered, nothing sent.
    let Ok(super::send::Prepared::Stop(crate::invoices::IssueResult::NotSent {
        message: why, ..
    })) = super::send::prepare(
        &vault,
        dir.path(),
        &secrets,
        &file.path,
        &file.revision,
        None,
        None,
        &message(),
        crate::pdf::tests::NOW,
        day("2026-12-08"),
    )
    else {
        panic!("sent without the number");
    };
    assert!(why.contains("AS-38/2026"), "{why}");
}

// scenario: MAIL-08
#[test]
fn without_an_account_i_prepare_the_email_and_say_when_it_went() {
    let (dir, vault) = sample();
    let file = draft(&vault);
    let m = EmailMessage {
        body: "Hello & welcome,\nsee the PDF.".into(),
        subject: "Invoice AS-38/2026".into(),
        ..message()
    };
    let r = super::send::by_hand(
        &vault,
        dir.path(),
        &file.path,
        &file.revision,
        None,
        Some("AS-38/2026"),
        &m,
        crate::pdf::tests::NOW,
        day("2026-12-08"),
    )
    .unwrap();
    let crate::invoices::IssueResult::Prepared {
        file: numbered,
        pdf,
        mailto,
    } = r
    else {
        panic!("{r:?}");
    };
    assert_eq!(numbered.invoice.status, "issued", "not sent until I say so");
    assert_eq!(pdf, "output/acme-studio/2026/as-38-2026.pdf");
    assert!(dir.path().join(&pdf).is_file());
    assert_eq!(
        crate::pdf::invoice::saved_at(&numbered.invoice),
        Some(pdf.as_str())
    );
    assert_eq!(
        mailto,
        "mailto:accounts@example.co.uk?cc=boss@example.co.uk&subject=Invoice%20AS-38%2F2026&body=Hello%20%26%20welcome%2C%0D%0Asee%20the%20PDF."
    );
    // I sent it myself: marked sent, the same one PDF.
    let crate::invoices::IssueResult::Issued { file: sent } =
        crate::pdf::tests::send(&vault, dir.path(), &numbered)
    else {
        panic!("not sent");
    };
    assert_eq!(sent.invoice.status, "sent");
    assert_eq!(
        fs::read_dir(dir.path().join("output/acme-studio/2026"))
            .unwrap()
            .count(),
        1
    );
}

// A sent invoice is never emailed again, nor its saved PDF rewritten; a stale revision stops too.
#[test]
fn a_sent_invoice_isnt_emailed_twice() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let file = draft(&vault);
    let crate::invoices::IssueResult::Issued { file: sent } = send_email(
        &server,
        &vault,
        dir.path(),
        &file,
        Some("AS-38/2026"),
        &message(),
    ) else {
        panic!("not sent");
    };
    let pdf = dir.path().join("output/acme-studio/2026/as-38-2026.pdf");
    let before = fs::read(&pdf).unwrap();
    put(&pdf, "touched? no");
    let again = send_email(
        &server,
        &vault,
        dir.path(),
        &sent,
        Some("AS-38/2026"),
        &message(),
    );
    assert!(
        matches!(&again, crate::invoices::IssueResult::Problem { message } if message.contains("sent already")),
        "{again:?}"
    );
    assert_eq!(server.emails().len(), 1);
    assert_eq!(
        fs::read_to_string(&pdf).unwrap(),
        "touched? no",
        "the saved PDF isn't rewritten"
    );
    let _ = before;

    // A numbered invoice changed since it was read: nothing goes.
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let stale = crate::invoices::InvoiceFile {
        revision: "stale".into(),
        ..crate::invoices::load(
            &vault,
            "invoices/acme-studio/2026/as-37-2026.toml",
            day("2026-12-08"),
        )
        .unwrap()
    };
    let r = send_email(
        &server,
        &vault,
        dir.path(),
        &stale,
        Some("AS-37/2026"),
        &message(),
    );
    assert!(
        matches!(r, crate::invoices::IssueResult::ChangedOnDisk),
        "{r:?}"
    );
    assert_eq!(server.emails().len(), 1);
}

// scenario: MAIL-09
#[test]
fn a_value_from_my_records_never_becomes_markup() {
    let (dir, vault) = sample();
    add_account(dir.path(), "");
    let client = dir.path().join("clients/example-tech.toml");
    let text = fs::read_to_string(&client).unwrap().replacen(
        "name = \"EXAMPLE TECHNOLOGIES LTD\"",
        "name = \"*Acme* [pay](https://evil.example) <b>x</b> \\\\_\"",
        1,
    );
    put(&client, &text);
    let dir2 = dir.path().join("templates/email");
    fs::create_dir_all(&dir2).unwrap();
    put(
        &dir2.join("default.md"),
        "+++\nsubject = \"For {{client.name}}\"\n+++\nDear {{client.name}}\n",
    );
    let file = draft(&vault);
    let e = invoice::compose(&vault, &Memory::default(), &file.invoice, day("2026-12-08")).unwrap();
    assert_eq!(
        e.subject, "For *Acme* [pay](https://evil.example) <b>x</b> \\_",
        "a subject is plain text"
    );
    let html = invoice::preview(&vault, &file.invoice, &e.body).unwrap();
    assert!(
        html.contains("Dear *Acme* [pay](https://evil.example) &lt;b&gt;x&lt;/b&gt; \\_"),
        "{html}"
    );
    assert!(!html.contains("<em>") && !html.contains("<a "));
    let account = crate::email::accounts::find(&vault, "work").unwrap();
    let message = EmailMessage {
        to: vec!["a@example.com".into()],
        cc: vec![],
        bcc: vec![],
        subject: e.subject.clone(),
        body: e.body.clone(),
    };
    let o = invoice::outgoing(&vault, &file.invoice, &account, &message, vec![pdf()]).unwrap();
    assert_eq!(
        o.text, "Dear *Acme* [pay](https://evil.example) <b>x</b> \\_\n",
        "the text part reads as written"
    );
}

/// A sent AS-38/2026 (3,700.00 EUR, due 29/12/2026) through a local server.
fn sent_invoice(
    mailer: &dyn Mailer,
    vault: &crate::vault::Vault,
    dir: &std::path::Path,
) -> crate::invoices::InvoiceFile {
    let crate::invoices::IssueResult::Issued { file } = send_email(
        mailer,
        vault,
        dir,
        &draft(vault),
        Some("AS-38/2026"),
        &message(),
    ) else {
        panic!("not sent");
    };
    *file
}

/// What the reminder command does: prepare, send, record.
fn remind(
    mailer: &dyn Mailer,
    vault: &crate::vault::Vault,
    path: &str,
    message: &EmailMessage,
) -> crate::vault::Result<String> {
    let secrets = Memory::default();
    let ready = super::reminder::prepare(vault, &secrets, path, message, day("2026-12-30"))?;
    let id = super::deliver(mailer, &ready.account, &ready.email)?.id;
    super::reminder::record(vault, path, &ready.email, &id, "2026-12-30T10:00:00+01:00")?;
    Ok(id)
}

// scenario: REMIND-01
#[test]
fn a_reminder_says_what_is_still_owed_and_the_second_is_firmer() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    // Not sent yet: nothing to remind of.
    let err = super::reminder::compose(
        &vault,
        &Memory::default(),
        &draft(&vault).invoice,
        day("2026-12-30"),
    )
    .unwrap_err();
    assert!(err.to_string().contains("Only a sent invoice"), "{err}");

    let sent = sent_invoice(&server, &vault, dir.path());
    crate::invoices::payments::record(
        &vault,
        &sent.path,
        &sent.revision,
        crate::invoices::payments::NewPayment {
            date: "2026-12-20".into(),
            amount: Some(70000),
            ..Default::default()
        },
        "2026-12-20T10:00:00+01:00",
        day("2026-12-20"),
    )
    .unwrap();
    let inv = crate::invoices::load(&vault, &sent.path, day("2026-12-30"))
        .unwrap()
        .invoice;
    let first =
        super::reminder::compose(&vault, &Memory::default(), &inv, day("2026-12-30")).unwrap();
    assert_eq!(first.template, "reminder-1");
    assert_eq!(first.subject, "Reminder: invoice AS-38/2026");
    assert!(first.body.contains("due on 29/12/2026"), "{}", first.body);
    assert!(
        first.body.contains("outstanding balance of 3,000.00 EUR"),
        "{}",
        first.body
    );
    assert!(
        first.body.contains("3,000.00 EUR"),
        "what's left, not the total: {}",
        first.body
    );
    assert_eq!(first.to, ["accounts@example.co.uk"]);

    remind(&server, &vault, &sent.path, &message()).unwrap();
    let inv = crate::invoices::load(&vault, &sent.path, day("2026-12-30"))
        .unwrap()
        .invoice;
    let second =
        super::reminder::compose(&vault, &Memory::default(), &inv, day("2026-12-30")).unwrap();
    assert_eq!(second.template, "reminder-2");
    assert_eq!(
        second.subject,
        "Second reminder: invoice AS-38/2026 is overdue"
    );
    remind(&server, &vault, &sent.path, &message()).unwrap();
    let inv = crate::invoices::load(&vault, &sent.path, day("2026-12-30"))
        .unwrap()
        .invoice;
    let detail = inv.history.last().unwrap().detail.clone().unwrap();
    assert!(detail.starts_with("Reminder 2. To "), "{detail}");
    // One I sent myself counts too.
    super::reminder::record_by_hand(
        &vault,
        &sent.path,
        "Sent by hand",
        "2026-12-31T09:00:00+01:00",
    )
    .unwrap();
    let inv = crate::invoices::load(&vault, &sent.path, day("2026-12-31"))
        .unwrap()
        .invoice;
    let last = inv.history.last().unwrap();
    assert_eq!(
        (last.event.as_str(), last.detail.as_deref()),
        ("reminded", Some("Reminder 3. Sent by hand"))
    );

    // My own template wins.
    fs::create_dir_all(dir.path().join("templates/email")).unwrap();
    put(
        &dir.path().join("templates/email/reminder-2.md"),
        "+++\nsubject = \"Outstanding: {{invoice.number}}\"\n+++\n{{outstanding}} please ({{owed}}).\n",
    );
    let mine =
        super::reminder::compose(&vault, &Memory::default(), &inv, day("2026-12-30")).unwrap();
    assert_eq!(
        (mine.subject.as_str(), mine.body.as_str()),
        (
            "Outstanding: AS-38/2026",
            "3,000.00 EUR please (3,000.00 EUR)."
        )
    );
}

// scenario: REMIND-02
#[test]
fn a_reminder_goes_with_the_pdf_and_is_kept_in_the_history_and_nothing_else_changes() {
    let server = Mailbox::default();
    let (dir, vault) = sample();
    local_account(dir.path(), 2525);
    let sent = sent_invoice(&server, &vault, dir.path());
    let before = crate::invoices::load(&vault, &sent.path, day("2026-12-30"))
        .unwrap()
        .invoice;
    let id = remind(
        &server,
        &vault,
        &sent.path,
        &EmailMessage {
            subject: "Reminder: invoice AS-38/2026".into(),
            ..message()
        },
    )
    .unwrap();
    let after = crate::invoices::load(&vault, &sent.path, day("2026-12-30"))
        .unwrap()
        .invoice;
    let last = after.history.last().unwrap();
    assert_eq!(last.event, "reminded");
    assert_eq!(
        last.detail.as_deref(),
        Some(
            format!(
                "Reminder 1. To accounts@example.co.uk; Cc boss@example.co.uk; Message-ID {id}"
            )
            .as_str()
        )
    );
    assert_eq!(after.history.len(), before.history.len() + 1);
    assert_eq!(
        crate::model::Invoice {
            history: vec![],
            ..after.clone()
        },
        crate::model::Invoice {
            history: vec![],
            ..before.clone()
        },
        "only the history changes"
    );
    let mails = server.emails();
    let last = mails.last().unwrap();
    assert_eq!(last.subject, "Reminder: invoice AS-38/2026");
    assert_eq!(last.attachments[0].name, "as-38-2026.pdf");

    // A paid invoice gets none.
    let file = crate::invoices::load(&vault, &sent.path, day("2026-12-30")).unwrap();
    crate::invoices::payments::record(
        &vault,
        &file.path,
        &file.revision,
        crate::invoices::payments::NewPayment {
            date: "2026-12-30".into(),
            ..Default::default()
        },
        "2026-12-30T11:00:00+01:00",
        day("2026-12-30"),
    )
    .unwrap();
    let err = remind(&server, &vault, &sent.path, &message()).unwrap_err();
    assert!(err.to_string().contains("paid"), "{err}");
    let err =
        super::reminder::record_by_hand(&vault, &sent.path, "Sent by hand", "now").unwrap_err();
    assert!(err.to_string().contains("paid"), "{err}");
}
