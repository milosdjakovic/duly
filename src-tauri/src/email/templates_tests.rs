use std::fs;

use super::invoice;
use super::secrets::Memory;
use super::templates::{self, TemplateDraft};
use crate::pdf::tests::{day, draft, sample};

fn put(path: &std::path::Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap(); // allow-direct-write
}

// scenario: MAIL-11
#[test]
fn the_apps_templates_are_listed_changed_in_the_vault_and_put_back() {
    let (dir, vault) = sample();
    let all = templates::list(&vault).unwrap();
    let names: Vec<&str> = all.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["default", "reminder-1", "reminder-2"]);
    assert_eq!(all[0].title.as_deref(), Some("Invoice email"));
    assert_eq!(
        all[0].subject,
        "Invoice {{invoice.number}} from {{identity.name}}"
    );
    assert!(
        all.iter()
            .all(|t| t.built_in && !t.in_vault && t.problem.is_none())
    );

    // Quotes, a backslash and a line break in the subject still make a template that reads.
    templates::save(
        &vault,
        "default",
        "Bill \"{{invoice.number}}\" C:\\x\nnext",
        "Hi {{client.name}}\r\n\r\nThanks",
    )
    .unwrap();
    let text = fs::read_to_string(dir.path().join("templates/email/default.md")).unwrap();
    assert!(text.starts_with("+++\nsubject = "), "{text}");
    let t = &templates::list(&vault).unwrap()[0];
    assert!(t.in_vault);
    assert_eq!(t.subject, "Bill \"{{invoice.number}}\" C:\\x next");
    assert_eq!(t.body, "Hi {{client.name}}\n\nThanks");
    let e = invoice::compose(
        &vault,
        &Memory::default(),
        &draft(&vault).invoice,
        day("2026-12-08"),
    )
    .unwrap();
    assert_eq!(e.subject, "Bill \"AS-38/2026\" C:\\x next");

    // Other keys in the front matter are kept.
    put(
        &dir.path().join("templates/email/reminder-1.md"),
        "+++\nsubject = \"R\"\nlang = \"de\"\n+++\nBody\n",
    );
    templates::save(&vault, "reminder-1", "R2", "Body").unwrap();
    let text = fs::read_to_string(dir.path().join("templates/email/reminder-1.md")).unwrap();
    assert!(
        text.contains("lang = \"de\"") && text.contains("subject = \"R2\""),
        "{text}"
    );

    templates::remove(&vault, "default").unwrap();
    let t = &templates::list(&vault).unwrap()[0];
    assert!(!t.in_vault);
    assert_eq!(
        t.subject,
        "Invoice {{invoice.number}} from {{identity.name}}"
    );
}

// scenario: MAIL-12
#[test]
fn the_preview_fills_a_template_from_an_invoice_or_from_examples() {
    let (_dir, vault) = sample();
    let file = draft(&vault);
    let d = TemplateDraft {
        subject: "Invoice {{invoice.number}}".into(),
        body: "Hello **{{client.name}}**, {{totl}}".into(),
    };
    let p = templates::preview(
        &vault,
        &Memory::default(),
        &d,
        Some(file.path.as_str()),
        day("2026-12-08"),
    )
    .unwrap();
    assert_eq!(p.subject, "Invoice AS-38/2026");
    assert!(
        p.html
            .contains("Hello <strong>EXAMPLE TECHNOLOGIES LTD</strong>"),
        "{}",
        p.html
    );
    assert_eq!(p.warnings, ["{{totl}} isn't a placeholder"]);
    assert_eq!(p.invoice.as_deref(), Some("a draft"));

    // A recent invoice when none is named.
    let p = templates::preview(&vault, &Memory::default(), &d, None, day("2026-12-08")).unwrap();
    assert!(p.invoice.is_some());

    // No invoices at all: the examples.
    let empty = tempfile::tempdir().unwrap();
    let vault = crate::vault::Vault::new(crate::vault::FileVault::open(empty.path()).unwrap());
    let p = templates::preview(&vault, &Memory::default(), &d, None, day("2026-12-08")).unwrap();
    assert_eq!(p.subject, "Invoice EX-37/26");
    assert!(p.html.contains("Example Ltd"), "{}", p.html);
    assert!(p.invoice.is_none());
}

// scenario: MAIL-13
#[test]
fn my_own_template_is_made_by_name_and_kept_while_a_client_uses_it() {
    let (dir, vault) = sample();
    assert_eq!(
        templates::create(&vault, "Weekly Retainer").unwrap(),
        "weekly-retainer"
    );
    assert!(
        templates::create(&vault, "weekly retainer").is_err(),
        "there already"
    );
    assert!(
        templates::create(&vault, "Default").is_err(),
        "a built-in's name"
    );
    let own = templates::list(&vault).unwrap().pop().unwrap();
    assert_eq!(own.name, "weekly-retainer");
    assert!(!own.built_in && own.in_vault);
    assert_eq!(
        own.subject,
        "Invoice {{invoice.number}} from {{identity.name}}"
    );
    assert!(templates::save(&vault, "../x", "s", "b").is_err());

    let client = dir.path().join("clients/example-tech.toml");
    let text = fs::read_to_string(&client).unwrap();
    put(
        &client,
        &format!("{text}\n[email]\ntemplate = \"weekly-retainer\"\n"),
    );
    assert_eq!(
        templates::list(&vault).unwrap().pop().unwrap().used_by,
        ["EXAMPLE TECHNOLOGIES LTD"]
    );
    let e = templates::remove(&vault, "weekly-retainer")
        .unwrap_err()
        .to_string();
    assert!(
        e.contains("EXAMPLE TECHNOLOGIES LTD uses this template"),
        "{e}"
    );
    put(&client, &text);
    templates::remove(&vault, "weekly-retainer").unwrap();
    assert_eq!(templates::list(&vault).unwrap().len(), 3);
}

// scenario: PH-08
#[test]
fn the_picker_offers_the_catalog_and_the_vaults_own_fields() {
    let (_dir, vault) = sample();
    let all = crate::placeholders::available::available(&vault).unwrap();
    let n = all.iter().find(|p| p.key == "invoice.number").unwrap();
    assert_eq!(n.example, "EX-37/26");
    assert!(
        all.iter()
            .find(|p| p.key == "vault")
            .unwrap()
            .file_paths_only
    );
    let po = all
        .iter()
        .find(|p| p.key == "client.custom.po_number")
        .unwrap();
    assert_eq!(po.example, "PO-88231");
}
