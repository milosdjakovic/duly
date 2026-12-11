use std::fs;

use super::*;
use crate::pdf::tests::{day, sample};
use crate::vault::FileVault;

/// The sample with AS-37/2026 sent.
fn sent_sample() -> (tempfile::TempDir, Vault) {
    let (dir, vault) = sample();
    let p = dir.path().join("invoices/acme-studio/2026/as-37-2026.toml");
    let text = fs::read_to_string(&p)
        .unwrap()
        .replace("status = \"draft\"", "status = \"sent\"");
    fs::write(&p, text).unwrap(); // allow-direct-write
    (dir, vault)
}

// scenario: EXP-01
#[test]
fn the_csv_has_a_row_per_invoice_issued_in_the_range_and_no_drafts() {
    let (_dir, vault) = sent_sample();
    // A draft dated by hand is still a draft.
    fs::create_dir_all(_dir.path().join("drafts")).unwrap();
    fs::write( // allow-direct-write
        _dir.path().join("drafts/d1.toml"),
        "format_version = 3\nstatus = \"draft\"\nidentity = \"acme-studio\"\nclient = \"example-tech\"\ncurrency = \"EUR\"\nissue_date = \"2026-09-15\"\n",
    )
    .unwrap();
    let csv = invoices_csv(
        &vault,
        day("2026-01-01"),
        day("2026-12-31"),
        day("2026-12-09"),
    )
    .unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], CSV_HEADER);
    assert_eq!(
        lines[1],
        "AS-37/2026,invoice,ACME STUDIO DOO,EXAMPLE TECHNOLOGIES LTD,2026-09-11,2026-09-11,2026-10-02,EUR,300.00,0.00,300.00,0.00,300.00,sent"
    );
    assert_eq!(lines.len(), 2);
    assert!(csv.ends_with("\r\n"));
    let none = invoices_csv(
        &vault,
        day("2026-10-01"),
        day("2026-12-31"),
        day("2026-12-09"),
    )
    .unwrap();
    assert_eq!(none, format!("{CSV_HEADER}\r\n"), "out of the range");
}

#[test]
fn csv_fields_and_amounts_read_in_any_spreadsheet() {
    assert_eq!(field("ACME, Ltd"), "\"ACME, Ltd\"");
    assert_eq!(field("say \"hi\""), "\"say \"\"hi\"\"\"");
    assert_eq!(field("plain"), "plain");
    assert_eq!(plain(123_450, "EUR"), "1234.50");
    assert_eq!(plain(-5, "EUR"), "-0.05");
    assert_eq!(plain(1500, "JPY"), "1500");
    assert_eq!(plain(1_234, "KWD"), "1.234");
}

// scenario: EXP-02
#[test]
fn the_pdfs_of_sent_invoices_in_a_range_go_to_a_folder_and_a_file_there_stays() {
    let (dir, vault) = sample();
    let out = tempfile::tempdir().unwrap();
    // Numbered but not sent: no PDF.
    let none = pdfs(
        &vault,
        dir.path(),
        day("2026-09-01"),
        day("2026-09-30"),
        out.path(),
        day("2026-12-09"),
    )
    .unwrap();
    assert_eq!(none.saved.len(), 0);
    let (dir, vault) = sent_sample();
    let out = tempfile::tempdir().unwrap();
    let done = pdfs(
        &vault,
        dir.path(),
        day("2026-09-01"),
        day("2026-09-30"),
        out.path(),
        day("2026-12-09"),
    )
    .unwrap();
    assert_eq!(done.saved.len(), 1, "{done:?}");
    assert!(done.saved[0].ends_with(".pdf"));
    let bytes = fs::read(out.path().join(&done.saved[0])).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    let again = pdfs(
        &vault,
        dir.path(),
        day("2026-09-01"),
        day("2026-09-30"),
        out.path(),
        day("2026-12-09"),
    )
    .unwrap();
    assert_eq!((again.saved.len(), again.skipped.len()), (0, 1));
    let none = pdfs(
        &vault,
        dir.path(),
        day("2026-10-01"),
        day("2026-10-31"),
        out.path(),
        day("2026-12-09"),
    )
    .unwrap();
    assert_eq!((none.saved.len(), none.skipped.len()), (0, 0));
}

// scenario: EXP-03
#[test]
fn a_backup_restores_as_a_working_vault() {
    let (dir, vault) = sample();
    fs::create_dir_all(dir.path().join(".duly/trash")).unwrap();
    fs::write(dir.path().join(".duly/trash/old.toml"), "x").unwrap(); // allow-direct-write
    let out = tempfile::tempdir().unwrap();
    let zip = backup(dir.path(), out.path(), "My Vault", day("2026-12-09")).unwrap();
    assert_eq!(zip.file_name().unwrap(), "my-vault backup 2026-12-09.zip");
    let second = backup(dir.path(), out.path(), "My Vault", day("2026-12-09")).unwrap();
    assert_eq!(
        second.file_name().unwrap(),
        "my-vault backup 2026-12-09 (2).zip"
    );

    let into = out.path().join("restored");
    restore(&zip, &into).unwrap();
    assert!(
        !into.join(".duly").exists(),
        "the app's own folder isn't in a backup"
    );
    let back = Vault::new(FileVault::open(&into).unwrap());
    let cards = |v: &Vault| {
        invoices::list(v, day("2026-12-09"))
            .unwrap()
            .into_iter()
            .map(|c| (c.path, c.number, c.status, c.total))
            .collect::<Vec<_>>()
    };
    assert_eq!(cards(&back), cards(&vault));
    assert_eq!(
        fs::read_to_string(into.join("clients/example-tech.toml")).unwrap(),
        fs::read_to_string(dir.path().join("clients/example-tech.toml")).unwrap()
    );

    // Only into an empty folder, and only a vault's backup.
    let err = restore(&zip, &into).unwrap_err();
    assert!(err.to_string().contains("empty folder"), "{err}");
    let not_zip = out.path().join("notes.zip");
    fs::write(&not_zip, "hello").unwrap(); // allow-direct-write
    let err = restore(&not_zip, &out.path().join("x")).unwrap_err();
    assert!(err.to_string().contains("isn't a backup"), "{err}");
}
