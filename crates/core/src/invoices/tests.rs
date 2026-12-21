use std::fs;
use std::path::Path;

use super::*;
use crate::model::{InvoiceBlock, LineTax};
use crate::vault::FileVault;

const NOW: &str = "2026-12-08T10:00:00+01:00";

struct Fixture {
    dir: tempfile::TempDir,
    vault: Vault,
}

impl Fixture {
    /// A copy of v9-sample: Acme Studio (RS) bills Example Technologies (GB, EUR, net 21 days).
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/vaults/v9-sample"),
            dir.path(),
        );
        let vault = Vault::new(FileVault::open(dir.path()).unwrap());
        Self { dir, vault }
    }
    /// Acme counts per client (decision 0022), and Example Technologies' prefix is EX.
    fn per_client() -> Self {
        let f = Self::new();
        f.edit(
            "identities/acme-studio/identity.toml",
            "pattern = \"{{identity.prefix}}-{{seq}}/{{year}}\"\nprefix = \"AS\"",
            "pattern = \"{{prefix}}-{{seq}}/{{yy}}\"\nprefix = \"AS\"\nscope = \"client\"\nreset = \"yearly\"\nseq_padding = 2",
        );
        f.append(
            "clients/example-tech.toml",
            "\n[numbering]\nprefix = \"EX\"\n",
        );
        f
    }
    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.dir.path().join(path)).unwrap()
    }
    fn exists(&self, path: &str) -> bool {
        self.dir.path().join(path).exists()
    }
    fn put(&self, path: &str, text: &str) {
        let full = self.dir.path().join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap(); // allow-direct-write
    }
    fn edit(&self, path: &str, from: &str, to: &str) {
        let text = self.read(path);
        assert!(text.contains(from), "{path} has no {from:?}");
        self.put(path, &text.replacen(from, to, 1));
    }
    fn append(&self, path: &str, text: &str) {
        let old = self.read(path);
        self.put(path, &(old + text));
    }
    /// A draft for `client` with `lines`, saved.
    fn draft(&self, client: &str, lines: Vec<Line>) -> InvoiceFile {
        let file = new_draft(&self.vault, Some(client), NOW, day("2026-12-08")).unwrap();
        let inv = Invoice {
            lines,
            ..file.invoice.clone()
        };
        saved(
            save(
                &self.vault,
                &file.path,
                inv,
                &file.revision,
                NOW,
                day("2026-12-08"),
            )
            .unwrap(),
        )
    }
    fn issue_on(&self, file: &InvoiceFile, on: &str, first: Option<&FirstNumber>) -> IssueResult {
        issue(&self.vault, &file.path, &file.revision, first, NOW, day(on)).unwrap()
    }
    /// Issues as of `on`, answering "first number?" with 1 in the company's format.
    fn preview_number(&self, file: &InvoiceFile) -> Option<String> {
        preview(&self.vault, &file.invoice, day("2026-12-08"))
            .unwrap()
            .number
    }

    fn issued(&self, file: &InvoiceFile, on: &str) -> InvoiceFile {
        let one = FirstNumber {
            seq: 1,
            pattern: "{{prefix}}-{{seq}}/{{yy}}".into(),
            seq_padding: Some(2),
        };
        match self.issue_on(file, on, None) {
            IssueResult::Issued { file } => *file,
            IssueResult::Needs {
                need: Need::First { .. },
            } => match self.issue_on(file, on, Some(&one)) {
                IssueResult::Issued { file } => *file,
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn day(s: &str) -> NaiveDate {
    compute::date(s).unwrap()
}

fn saved(r: InvoiceSave) -> InvoiceFile {
    match r {
        InvoiceSave::Saved { file } => *file,
        other => panic!("{other:?}"),
    }
}

fn period(start: &str, end: &str) -> Option<Period> {
    Some(Period {
        start: start.into(),
        end: end.into(),
        ..Default::default()
    })
}

fn week_line() -> Line {
    Line {
        description: "Software development (07/09/2026 - 11/09/2026)".into(),
        quantity: Some(1.0),
        unit: Some("week".into()),
        rate: Some(30000),
        period: period("2026-09-07", "2026-09-11"),
        ..Default::default()
    }
}

fn amount_line(text: &str, amount: i64) -> Line {
    Line {
        description: text.into(),
        amount,
        ..Default::default()
    }
}

fn taxed(code: &str, amount: i64) -> Line {
    Line {
        tax: Some(LineTax {
            code: code.into(),
            ..Default::default()
        }),
        ..amount_line(code, amount)
    }
}

// scenario: INV-10
#[test]
fn a_one_off_invoice_with_a_week_and_a_piece_of_work_saves_and_reads_back() {
    let f = Fixture::new();
    let file = f.draft(
        "example-tech",
        vec![week_line(), amount_line("Website redesign", 120000)],
    );
    assert_eq!(file.path, "drafts/2026-12-08-example-tech.toml");
    assert_eq!(
        f.read("drafts/2026-12-08-example-tech.toml"),
        r#"format_version = 9
status = "draft"
client = "example-tech"

[[history]]
at = "2026-12-08T10:00:00+01:00"
event = "created"

[[lines]]
description = "Software development (07/09/2026 - 11/09/2026)"
quantity = 1.0
unit = "week"
rate = 30000
amount = 30000

[lines.period]
start = "2026-09-07"
end = "2026-09-11"

[[lines]]
description = "Website redesign"
amount = 120000
"#
    );
    let back = load(&f.vault, &file.path, day("2026-12-08")).unwrap();
    let c = back.computed;
    assert_eq!(c.currency.as_deref(), Some("EUR"));
    assert_eq!(
        c.lines.iter().map(|l| l.amount).collect::<Vec<_>>(),
        [30000, 120000]
    );
    assert_eq!(
        (c.totals.subtotal, c.totals.tax, c.totals.total),
        (150000, 0, 150000)
    );
    assert_eq!(c.tax_summary.len(), 1);
    assert_eq!(c.tax_summary[0].category, "O");
    assert!(
        c.tax_summary[0]
            .note
            .as_deref()
            .unwrap()
            .starts_with("VAT not charged")
    );
    assert_eq!(c.to.name, "EXAMPLE TECHNOLOGIES LTD");
    assert_eq!(c.from.name, "ACME STUDIO DOO");
    assert_eq!(c.from.payment[0].value, "XX00 0000 0000 0000 0000 00");
    assert_eq!(c.warnings, Vec::<String>::new());
}

// scenario: INV-11
#[test]
fn a_line_from_a_service_has_its_text_with_the_period_and_the_clients_price() {
    let f = Fixture::new();
    let line = line_from_service(
        &f.vault,
        "software-development",
        Some("example-tech"),
        period("2026-09-07", "2026-09-11"),
        None,
    )
    .unwrap();
    assert_eq!(
        line,
        Line {
            description: "Software Development Services (07/09/2026 - 11/09/2026)".into(),
            quantity: Some(1.0),
            unit: Some("week".into()),
            rate: Some(25000),
            amount: 25000,
            // The service names no code: the line's tax follows the client (automatic).
            tax: None,
            period: period("2026-09-07", "2026-09-11"),
            service: Some("software-development".into()),
            ..Default::default()
        }
    );
    let inv = Invoice {
        client: Some("example-tech".into()),
        lines: vec![line],
        ..Default::default()
    };
    let c = preview(&f.vault, &inv, day("2026-12-08")).unwrap();
    assert_eq!(
        c.lines[0].tax.as_ref().map(|t| t.code.as_str()),
        Some("rs-services-abroad")
    );

    // A service that names its code gives it to the line through the chain, not pinned on it, so
    // a code chosen for the whole invoice still wins (TAX-12).
    f.edit(
        "services.toml",
        "internal_ref = \"SD-1\"",
        "internal_ref = \"SD-1\"\ntax = \"rs-standard\"",
    );
    let named = line_from_service(
        &f.vault,
        "software-development",
        Some("example-tech"),
        None,
        None,
    )
    .unwrap();
    assert_eq!(named.tax, None, "automatic");
    let mut inv = Invoice {
        client: Some("example-tech".into()),
        lines: vec![named],
        ..Default::default()
    };
    let code = |inv: &Invoice| {
        preview(&f.vault, inv, day("2026-12-08")).unwrap().lines[0]
            .tax
            .as_ref()
            .map(|t| t.code.clone())
    };
    assert_eq!(code(&inv).as_deref(), Some("rs-standard"));
    inv.tax = Some("rs-not-vat-registered".into());
    assert_eq!(code(&inv).as_deref(), Some("rs-not-vat-registered"));
}

// scenario: INV-12
#[test]
fn a_draft_follows_the_client_and_an_issued_invoice_keeps_what_it_had() {
    let f = Fixture::per_client();
    let draft = f.draft("example-tech", vec![week_line()]);
    f.edit("clients/example-tech.toml", "1 Example Road", "2 New Road");
    let again = load(&f.vault, &draft.path, day("2026-12-08")).unwrap();
    assert_eq!(again.computed.to.address[0], "2 New Road");

    let issued = f.issued(&again, "2026-12-08");
    f.edit("clients/example-tech.toml", "2 New Road", "3 Later Road");
    let later = load(&f.vault, &issued.path, day("2026-12-09")).unwrap();
    assert_eq!(later.computed.to.address[0], "2 New Road");
    assert_eq!(later.invoice.snapshot.unwrap().to.address[0], "2 New Road");
}

// scenario: INV-03
#[test]
fn editing_a_block_leaves_issued_invoices_as_they_were() {
    let f = Fixture::per_client();
    f.edit("vault.toml", "eu = [\"AT\"", "eu = [\"GB\", \"AT\"");
    let draft = f.draft("example-tech", vec![week_line()]);
    let issued = f.issued(&draft, "2026-12-08");
    f.edit(
        "blocks/eu-note.toml",
        "VAT reverse charge applies.",
        "New wording.",
    );
    let later = load(&f.vault, &issued.path, day("2026-12-09")).unwrap();
    let texts: Vec<_> = later
        .computed
        .blocks
        .iter()
        .map(|b| b.text.clone().unwrap_or_default())
        .collect();
    assert!(
        texts.contains(&"VAT reverse charge applies.".to_owned()),
        "{texts:?}"
    );

    let next = f.draft("example-tech", vec![week_line()]);
    let texts: Vec<_> = next
        .computed
        .blocks
        .iter()
        .map(|b| b.text.clone().unwrap_or_default())
        .collect();
    assert!(texts.contains(&"New wording.".to_owned()), "{texts:?}");
}

// scenario: INV-13
#[test]
fn issuing_gives_the_next_number_in_the_clients_series() {
    let f = Fixture::per_client();
    f.put(
        "clients/other-co.toml",
        "name = \"Other Co\"\ncountry = \"DE\"\n\n[numbering]\nprefix = \"OC\"\n",
    );
    let first = f.issued(&f.draft("example-tech", vec![week_line()]), "2026-12-01");
    assert_eq!(first.invoice.number.as_deref(), Some("EX-01/26"));
    let draft = f.draft("example-tech", vec![week_line()]);
    assert_eq!(draft.invoice.number, None);
    let second = f.issued(&draft, "2026-12-08");
    assert_eq!(second.invoice.number.as_deref(), Some("EX-02/26"));
    assert_eq!(second.path, "invoices/acme-studio/2026/ex-02-26.toml");
    assert!(!f.exists(&draft.path));
    let other = f.issued(&f.draft("other-co", vec![week_line()]), "2026-12-08");
    assert_eq!(other.invoice.number.as_deref(), Some("OC-01/26"));
}

// scenario: INV-14
#[test]
fn a_series_started_before_the_app_continues_in_its_own_format() {
    let f = Fixture::per_client();
    f.edit(
        "clients/example-tech.toml",
        "prefix = \"EX\"",
        "prefix = \"XT\"",
    );
    let draft = f.draft("example-tech", vec![week_line()]);
    let IssueResult::Needs {
        need:
            Need::First {
                prefix,
                year,
                formats,
                ..
            },
    } = f.issue_on(&draft, "2026-12-08", None)
    else {
        panic!("expected the first-number question")
    };
    assert_eq!((prefix.as_str(), year), ("XT", 2026));
    assert_eq!(
        formats
            .iter()
            .map(|x| x.example.as_str())
            .collect::<Vec<_>>(),
        ["XT-01/26", "XT-01/2026"]
    );
    assert!(
        f.exists(&draft.path),
        "nothing is written before the answer"
    );

    let first = FirstNumber {
        seq: 37,
        pattern: "{{prefix}}-{{seq}}/{{year}}".into(),
        seq_padding: Some(2),
    };
    let IssueResult::Issued { file } = f.issue_on(&draft, "2026-12-08", Some(&first)) else {
        panic!()
    };
    assert_eq!(file.invoice.number.as_deref(), Some("XT-37/2026"));
    let next = f.issued(&f.draft("example-tech", vec![week_line()]), "2026-12-09");
    assert_eq!(next.invoice.number.as_deref(), Some("XT-38/2026"));
    // 2027 starts a new series, in the company's format.
    let IssueResult::Needs {
        need: Need::First { formats, .. },
    } = f.issue_on(
        &f.draft("example-tech", vec![week_line()]),
        "2027-01-04",
        None,
    )
    else {
        panic!()
    };
    assert_eq!(formats[0].example, "XT-01/27");
}

// scenario: INV-15
#[test]
fn decembers_work_issued_in_january_takes_the_new_years_number() {
    let f = Fixture::per_client();
    let file = new_draft(&f.vault, Some("example-tech"), NOW, day("2027-01-10")).unwrap();
    let inv = Invoice {
        period: period("2026-12-01", "2026-12-31"),
        lines: vec![amount_line("December", 100000)],
        ..file.invoice.clone()
    };
    let draft = saved(
        save(
            &f.vault,
            &file.path,
            inv,
            &file.revision,
            NOW,
            day("2027-01-10"),
        )
        .unwrap(),
    );
    let issued = f.issued(&draft, "2027-01-10");
    let inv = issued.invoice;
    assert_eq!(inv.number.as_deref(), Some("EX-01/27"));
    assert_eq!(inv.issue_date.as_deref(), Some("2027-01-10"));
    assert_eq!(inv.supply_date.as_deref(), Some("2026-12-31"));
    assert_eq!(issued.path, "invoices/acme-studio/2027/ex-01-27.toml");
}

// scenario: INV-16
#[test]
fn the_due_date_follows_the_client_then_the_company_then_the_vault() {
    let f = Fixture::per_client();
    f.edit("vault.toml", "days = 14", "days = 30");
    f.append(
        "identities/acme-studio/identity.toml",
        "\n[terms]\ntype = \"net\"\ndays = 14\n",
    );
    f.put(
        "clients/other-co.toml",
        "name = \"Other Co\"\n\n[numbering]\nprefix = \"OC\"\n",
    );
    let theirs = f.issued(&f.draft("example-tech", vec![week_line()]), "2026-10-01");
    assert_eq!(theirs.invoice.due_date.as_deref(), Some("2026-10-22"));
    let company = f.issued(&f.draft("other-co", vec![week_line()]), "2026-10-01");
    assert_eq!(company.invoice.due_date.as_deref(), Some("2026-10-15"));

    // Before it's sent, the due date is mine to change.
    let inv = Invoice {
        due_date: Some("2026-11-01".into()),
        ..company.invoice.clone()
    };
    let changed = saved(
        save(
            &f.vault,
            &company.path,
            inv,
            &company.revision,
            NOW,
            day("2026-10-02"),
        )
        .unwrap(),
    );
    assert_eq!(changed.computed.due_date.as_deref(), Some("2026-11-01"));
}

// scenario: INV-17
#[test]
fn the_bank_account_follows_the_currency() {
    let f = Fixture::new();
    f.append(
        "identities/acme-studio/identity.toml",
        "\n[[payment_accounts]]\nid = \"usd\"\ncurrencies = [\"USD\"]\nfields = [{ label = \"Account\", value = \"XX00 1111\" }]\n",
    );
    let file = f.draft("example-tech", vec![week_line()]);
    let inv = Invoice {
        currency: Some("usd".into()),
        ..file.invoice.clone()
    };
    let usd = preview(&f.vault, &inv, day("2026-12-08")).unwrap();
    assert_eq!(usd.currency.as_deref(), Some("USD"));
    assert_eq!(usd.from.payment[0].value, "XX00 1111");

    let inv = Invoice {
        currency: Some("GBP".into()),
        ..file.invoice
    };
    let gbp = preview(&f.vault, &inv, day("2026-12-08")).unwrap();
    assert_eq!(gbp.from.payment, vec![]);
    assert_eq!(gbp.warnings, ["Acme Studio has no bank account for GBP."]);
}

// scenario: INV-18
#[test]
fn sending_a_draft_numbers_it_and_locks_it() {
    let f = Fixture::per_client();
    let draft = f.draft("example-tech", vec![amount_line("Website", 1000)]);
    // A new series asks first, and nothing is written.
    let before = f.read(&draft.path);
    let asked = send(
        &f.vault,
        &draft.path,
        &draft.revision,
        None,
        NOW,
        day("2026-12-08"),
        &|_| Ok(None),
    )
    .unwrap();
    assert!(
        matches!(
            asked,
            IssueResult::Needs {
                need: Need::First { .. }
            }
        ),
        "{asked:?}"
    );
    assert_eq!(f.read(&draft.path), before);

    let one = FirstNumber {
        seq: 1,
        pattern: "{{prefix}}-{{seq}}/{{yy}}".into(),
        seq_padding: Some(2),
    };
    let IssueResult::Issued { file: sent } = send(
        &f.vault,
        &draft.path,
        &draft.revision,
        Some(&one),
        NOW,
        day("2026-12-08"),
        &|_| Ok(None),
    )
    .unwrap() else {
        panic!("not sent");
    };
    assert_eq!(sent.invoice.number.as_deref(), Some("EX-01/26"));
    assert_eq!(sent.invoice.status, "sent");
    assert_eq!(
        sent.invoice
            .history
            .iter()
            .map(|h| h.event.as_str())
            .collect::<Vec<_>>(),
        ["created", "issued", "sent"]
    );
    assert!(!f.exists(&draft.path), "the draft moved");
    let mut inv = sent.invoice.clone();
    inv.lines[0].description = "Changed".into();
    assert!(
        save(
            &f.vault,
            &sent.path,
            inv,
            &sent.revision,
            NOW,
            day("2026-12-09")
        )
        .is_err()
    );
}

// scenario: INV-20
#[test]
fn a_numbered_invoice_not_sent_can_be_fixed_then_sent_with_its_number() {
    let f = Fixture::per_client();
    let issued = f.issued(
        &f.draft("example-tech", vec![amount_line("Webiste", 1000)]),
        "2026-12-08",
    );
    let mut inv = issued.invoice.clone();
    inv.lines[0].description = "Website".into();
    inv.number = Some("HACKED-1".into());
    let fixed = saved(
        save(
            &f.vault,
            &issued.path,
            inv,
            &issued.revision,
            NOW,
            day("2026-12-08"),
        )
        .unwrap(),
    );
    assert_eq!(fixed.invoice.lines[0].description, "Website");
    assert_eq!(
        fixed.invoice.number.as_deref(),
        Some("EX-01/26"),
        "the number isn't editable"
    );
    assert_eq!(
        fixed
            .invoice
            .history
            .iter()
            .map(|h| h.event.as_str())
            .collect::<Vec<_>>(),
        ["created", "issued", "edited"]
    );

    assert_eq!(fixed.invoice.state(), "issued", "shown as Not sent");
    let IssueResult::Issued { file: sent } = send(
        &f.vault,
        &fixed.path,
        &fixed.revision,
        None,
        NOW,
        day("2026-12-08"),
        &|_| Ok(None),
    )
    .unwrap() else {
        panic!("not sent");
    };
    assert_eq!(sent.invoice.status, "sent");
    assert_eq!(
        sent.invoice.number.as_deref(),
        Some("EX-01/26"),
        "keeps its number"
    );
    assert_eq!(sent.path, fixed.path);
    let before = f.read(&sent.path);
    let mut inv = sent.invoice.clone();
    inv.lines[0].description = "Changed".into();
    let err = save(
        &f.vault,
        &sent.path,
        inv,
        &sent.revision,
        NOW,
        day("2026-12-09"),
    )
    .unwrap_err();
    assert!(err.to_string().contains("sent"), "{err}");
    assert_eq!(f.read(&sent.path), before);
}

// scenario: INV-19
#[test]
fn a_client_without_a_prefix_cant_be_numbered() {
    let f = Fixture::per_client();
    f.put("clients/other-co.toml", "name = \"Other Co\"\n");
    let draft = f.draft("other-co", vec![week_line()]);
    let before = f.read(&draft.path);
    assert_eq!(
        f.issue_on(&draft, "2026-12-08", None),
        IssueResult::Needs {
            need: Need::Prefix {
                client: "Other Co".into()
            }
        }
    );
    assert_eq!(f.read(&draft.path), before);
    assert!(!f.exists("invoices/acme-studio/2026/oc-01-26.toml"));
}

// scenario: INV-06
#[test]
fn vat_charged_beside_a_not_charged_note_is_flagged() {
    let f = Fixture::new();
    let file = f.draft(
        "example-tech",
        vec![
            taxed("rs-standard", 10000),
            taxed("rs-services-abroad", 10000),
        ],
    );
    assert_eq!(
        file.computed.warnings,
        [
            "Some lines charge VAT at 20 %, but the note of \"No Serbian VAT: services to a foreign client\" says VAT isn't charged. Check the tax on each line."
        ]
    );
    // Nothing is changed for me.
    assert_eq!(file.computed.totals.tax, 2000);
}

#[test]
fn tax_is_rounded_once_per_rate_on_the_sum_of_its_lines() {
    let f = Fixture::new();
    let file = f.draft(
        "example-tech",
        vec![taxed("rs-standard", 103), taxed("rs-standard", 103)],
    );
    // Per line: 20.6 → 21, twice = 42. On the sum: 206 × 20 % = 41.2 → 41.
    assert_eq!(file.computed.tax_summary.len(), 1);
    assert_eq!(
        (
            file.computed.tax_summary[0].base,
            file.computed.tax_summary[0].tax
        ),
        (206, 41)
    );
    assert_eq!(file.computed.totals.total, 247);
}

#[test]
fn quantity_times_rate_rounds_half_away_from_zero() {
    assert_eq!(compute::line_amount(7.5, 333), 2498);
    assert_eq!(compute::line_amount(-7.5, 333), -2498);
    assert_eq!(compute::line_amount(0.125, 100), 13);
    assert_eq!(compute::line_amount(1.0, 0), 0);
    assert_eq!(compute::line_amount(3.0, 1500), 4500); // a 0-digit currency (JPY) is the same math
}

#[test]
fn numbers_follow_issue_dates_within_a_series() {
    let f = Fixture::per_client();
    f.issued(&f.draft("example-tech", vec![week_line()]), "2026-12-08");
    let late = f.draft("example-tech", vec![week_line()]);
    assert_eq!(
        f.issue_on(&late, "2026-12-01", None),
        IssueResult::Needs {
            need: Need::Earlier {
                number: "EX-01/26".into(),
                date: "2026-12-08".into()
            }
        }
    );
}

#[test]
fn only_drafts_can_be_deleted() {
    let f = Fixture::per_client();
    let draft = f.draft("example-tech", vec![week_line()]);
    let issued = f.issued(&f.draft("example-tech", vec![week_line()]), "2026-12-08");
    assert!(delete_draft(&f.vault, &issued.path).is_err());
    assert!(f.exists(&issued.path));
    delete_draft(&f.vault, &draft.path).unwrap();
    assert!(!f.exists(&draft.path));
}

#[test]
fn unknown_keys_survive_draft_issue_edit_and_sent() {
    let f = Fixture::per_client();
    let draft = f.draft("example-tech", vec![week_line()]);
    f.edit(
        &draft.path,
        "status = \"draft\"",
        "status = \"draft\"\nmy_ref = \"K-1\"",
    );
    f.edit(
        &draft.path,
        "amount = 30000",
        "amount = 30000\nline_ref = \"L-1\"",
    );
    let draft = load(&f.vault, &draft.path, day("2026-12-08")).unwrap();
    let issued = f.issued(&draft, "2026-12-08");
    let mut inv = issued.invoice.clone();
    inv.notes = Some("Thanks".into());
    let edited = saved(
        save(
            &f.vault,
            &issued.path,
            inv,
            &issued.revision,
            NOW,
            day("2026-12-08"),
        )
        .unwrap(),
    );
    let sent = saved(
        mark_sent(
            &f.vault,
            &edited.path,
            &edited.revision,
            NOW,
            day("2026-12-08"),
            None,
        )
        .unwrap(),
    );
    let text = f.read(&sent.path);
    assert!(text.contains("my_ref = \"K-1\""), "{text}");
    assert!(text.contains("line_ref = \"L-1\""), "{text}");
}

#[test]
fn text_written_on_a_draft_prints_with_the_blocks() {
    let f = Fixture::new();
    let file = f.draft("example-tech", vec![week_line()]);
    let inv = Invoice {
        blocks: vec![InvoiceBlock {
            text: Some("Thanks for the project.".into()),
            ..Default::default()
        }],
        ..file.invoice.clone()
    };
    let c = preview(&f.vault, &inv, day("2026-12-08")).unwrap();
    // Text without a placement prints after the lines, before the payment details.
    assert_eq!(
        c.blocks
            .iter()
            .map(|b| b.text.as_deref().unwrap_or_default())
            .collect::<Vec<_>>(),
        [
            "Thanks for the project.",
            "For payments from abroad, please use this purpose code."
        ]
    );
}

#[test]
fn the_list_shows_drafts_first_then_latest_issued() {
    let f = Fixture::per_client();
    fs::remove_dir_all(f.dir.path().join("invoices")).unwrap();
    f.issued(
        &f.draft("example-tech", vec![amount_line("a", 100)]),
        "2026-12-01",
    );
    f.issued(
        &f.draft("example-tech", vec![amount_line("b", 200)]),
        "2026-12-05",
    );
    f.draft("example-tech", vec![amount_line("c", 300)]);
    let cards = list(&f.vault, day("2026-12-08")).unwrap();
    assert_eq!(
        cards
            .iter()
            .map(|c| (
                c.number.clone(),
                c.status.as_str(),
                c.total,
                c.currency.as_deref(),
                c.client_name.as_str()
            ))
            .collect::<Vec<_>>(),
        [
            // A draft's total and currency are worked out as the editor shows them.
            (None, "draft", 300, Some("EUR"), "EXAMPLE TECHNOLOGIES LTD"),
            (
                Some("EX-02/26".into()),
                "issued",
                200,
                Some("EUR"),
                "EXAMPLE TECHNOLOGIES LTD"
            ),
            (
                Some("EX-01/26".into()),
                "issued",
                100,
                Some("EUR"),
                "EXAMPLE TECHNOLOGIES LTD"
            ),
        ]
    );
}

#[test]
fn a_numbered_file_marked_draft_is_an_issued_invoice() {
    // Before this feature, `draft` meant "not sent yet": such a file keeps its number.
    let f = Fixture::new();
    let path = "invoices/acme-studio/2026/as-37-2026.toml";
    let file = load(&f.vault, path, day("2026-12-08")).unwrap();
    assert_eq!(file.invoice.state(), "issued");
    assert_eq!(
        list(&f.vault, day("2026-12-08")).unwrap()[0].status,
        "issued"
    );
    let mut inv = file.invoice.clone();
    inv.notes = Some("Thanks".into());
    let saved = saved(save(&f.vault, path, inv, &file.revision, NOW, day("2026-12-08")).unwrap());
    assert_eq!(saved.invoice.number.as_deref(), Some("AS-37/2026"));
    assert!(delete_draft(&f.vault, path).is_err());
}

// scenario: INV-13
#[test]
fn a_draft_shows_the_number_it_would_get() {
    let f = Fixture::per_client();
    let first = f.draft("example-tech", vec![amount_line("a", 100)]);
    // A new series asks first: no number to show yet.
    assert_eq!(f.preview_number(&first), None);
    f.issued(&first, "2026-12-01");
    let next = f.draft("example-tech", vec![amount_line("b", 200)]);
    assert_eq!(f.preview_number(&next).as_deref(), Some("EX-02/26"));
    let loaded = load(&f.vault, &next.path, day("2026-12-08")).unwrap();
    assert_eq!(loaded.computed.number.as_deref(), Some("EX-02/26"));
}

/// Sends `draft` as of 8 December, starting a new series at 01.
fn send_now(f: &Fixture, draft: &InvoiceFile) -> InvoiceFile {
    let one = FirstNumber {
        seq: 1,
        pattern: "{{prefix}}-{{seq}}/{{yy}}".into(),
        seq_padding: Some(2),
    };
    match send(
        &f.vault,
        &draft.path,
        &draft.revision,
        Some(&one),
        NOW,
        day("2026-12-08"),
        &|_| Ok(None),
    )
    .unwrap()
    {
        IssueResult::Issued { file } => *file,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_broken_numbered_file_doesnt_stop_a_draft_from_opening() {
    let f = Fixture::per_client();
    let draft = f.draft("example-tech", vec![amount_line("Website", 1000)]);
    f.put("invoices/acme-studio/2026/broken.toml", "number = [");
    assert!(load(&f.vault, &draft.path, day("2026-12-08")).is_ok());
    assert_eq!(f.preview_number(&draft), None);
}

#[test]
fn a_broken_client_marks_its_draft_and_its_sent_invoices_still_open() {
    let f = Fixture::per_client();
    let sent = send_now(
        &f,
        &f.draft("example-tech", vec![amount_line("Website", 1000)]),
    );
    let draft = f.draft("example-tech", vec![amount_line("Logo", 500)]);
    f.append("clients/example-tech.toml", "\nname = [");
    let cards = list(&f.vault, day("2026-12-08")).unwrap();
    let card = cards.iter().find(|c| c.path == draft.path).unwrap();
    assert!(card.problem.is_some(), "{card:?}");
    let opened = load(&f.vault, &sent.path, day("2026-12-08")).unwrap();
    assert_eq!(opened.computed.totals.total, 1000);
}

// scenario: INV-12
#[test]
fn a_sent_invoice_keeps_no_tax_and_no_due_date_when_rules_are_added_later() {
    let f = Fixture::per_client();
    // Nothing applies to a client in GB, and no terms anywhere.
    f.edit("tax.toml", "default = \"rs-not-vat-registered\"\n", "");
    f.edit(
        "identities/acme-studio/identity.toml",
        "tax_abroad = \"rs-services-abroad\"\n",
        "",
    );
    f.edit(
        "tax.toml",
        "not_countries = [\"RS\"]",
        "not_countries = [\"RS\", \"GB\"]",
    );
    f.edit("vault.toml", "[terms]", "[old_terms]");
    f.edit("clients/example-tech.toml", "[terms]", "[old_terms]");
    let sent = send_now(
        &f,
        &f.draft("example-tech", vec![amount_line("Website", 1000)]),
    );
    assert_eq!(sent.computed.lines[0].tax, None);
    assert_eq!(sent.computed.due_date, None);

    // Later a 20 % default and terms of 14 days.
    f.edit(
        "tax.toml",
        "format_version = 9\n",
        "format_version = 9\ndefault = \"rs-standard\"\n",
    );
    f.edit("vault.toml", "[old_terms]", "[terms]");
    let later = load(&f.vault, &sent.path, day("2026-12-20")).unwrap();
    assert_eq!(later.computed.lines[0].tax, None);
    assert_eq!(later.computed.totals.total, 1000);
    assert_eq!(later.computed.due_date, None);
}

#[test]
fn a_service_priced_in_another_currency_leaves_the_rate_to_type() {
    let f = Fixture::new();
    let eur = line_from_service(
        &f.vault,
        "software-development",
        Some("example-tech"),
        None,
        Some("EUR"),
    )
    .unwrap();
    assert_eq!(eur.rate, Some(25000));
    let jpy = line_from_service(
        &f.vault,
        "software-development",
        Some("example-tech"),
        None,
        Some("JPY"),
    )
    .unwrap();
    assert_eq!((jpy.rate, jpy.amount), (None, 0));
    assert_eq!(jpy.description, eur.description);
}

#[test]
fn a_first_number_pattern_that_would_repeat_is_refused() {
    let f = Fixture::per_client();
    let draft = f.draft("example-tech", vec![amount_line("Website", 1000)]);
    let refused = |pattern: &str| {
        let first = FirstNumber {
            seq: 1,
            pattern: pattern.into(),
            seq_padding: Some(2),
        };
        match f.issue_on(&draft, "2026-12-08", Some(&first)) {
            IssueResult::Needs {
                need: Need::First { problem, .. },
            } => problem,
            other => panic!("{pattern}: {other:?}"),
        }
    };
    for pattern in [
        "{{prefix}}-01/{{yy}}",     // no counter
        "{{prefix}}-{{seq}}",       // yearly reset, no year
        "AS-{{seq}}/{{yy}}",        // per client, no prefix
        "{{prefix}}-{{sq}}/{{yy}}", // a typo
    ] {
        assert!(refused(pattern).is_some(), "{pattern} was taken");
    }
    assert!(f.exists(&draft.path), "nothing was numbered");
    // Spaces inside the braces are fine.
    let ok = FirstNumber {
        seq: 1,
        pattern: "{{ prefix }}-{{ seq }}/{{ yy }}".into(),
        seq_padding: Some(2),
    };
    assert!(matches!(
        f.issue_on(&draft, "2026-12-08", Some(&ok)),
        IssueResult::Issued { .. }
    ));
}

mod paying {
    use super::*;
    use crate::invoices::payments::{self, NewPayment};

    /// A sent invoice of 300.00 EUR issued on 2026-09-11, due 21 days later.
    fn sent(f: &Fixture) -> InvoiceFile {
        let draft = f.draft("example-tech", vec![amount_line("A week", 30000)]);
        let one = FirstNumber {
            seq: 1,
            pattern: "{{prefix}}-{{seq}}/{{yy}}".into(),
            seq_padding: Some(2),
        };
        match send(
            &f.vault,
            &draft.path,
            &draft.revision,
            Some(&one),
            NOW,
            day("2026-09-11"),
            &|_| Ok(None),
        )
        .unwrap()
        {
            IssueResult::Issued { file } => *file,
            other => panic!("{other:?}"),
        }
    }

    fn pay(
        f: &Fixture,
        file: &InvoiceFile,
        date: &str,
        amount: Option<i64>,
    ) -> Result<InvoiceSave> {
        let p = NewPayment {
            date: date.into(),
            amount,
            method: Some("bank".into()),
            note: None,
            ..Default::default()
        };
        payments::record(
            &f.vault,
            &file.path,
            &file.revision,
            p,
            NOW,
            day("2026-12-08"),
        )
    }

    // scenario: PAY-01
    #[test]
    fn marking_a_sent_invoice_paid_records_the_payment() {
        let f = Fixture::per_client();
        let file = sent(&f);
        let paid = saved(pay(&f, &file, "2026-09-25", None).unwrap());
        assert_eq!(paid.invoice.status, "paid");
        assert_eq!(paid.invoice.payments.len(), 1);
        assert_eq!(paid.invoice.payments[0].amount, 30000, "all that was owed");
        assert_eq!(paid.invoice.payments[0].date, "2026-09-25");
        let h = paid.invoice.history.last().unwrap();
        assert_eq!(
            (h.event.as_str(), h.detail.as_deref()),
            ("paid", Some("300.00 EUR on 2026-09-25"))
        );
        let text = f.read(&file.path);
        assert!(
            text.contains("[[payments]]") && text.contains("status = \"paid\""),
            "{text}"
        );
    }

    // scenario: TAX-16
    #[test]
    fn a_payment_can_record_what_arrived_in_another_currency_then_or_later() {
        let f = Fixture::per_client();
        let file = sent(&f);
        // The company watches no limit in another currency: nothing to ask.
        assert_eq!(file.received_in, None);
        f.append(
            "identities/acme-studio/identity.toml",
            "\n[[tax_thresholds]]\namount = 800000000\ncurrency = \"RSD\"\nbasis = \"paid\"\n",
        );
        let file = crate::invoices::load(&f.vault, &file.path, day("2026-12-08")).unwrap();
        assert_eq!(
            file.received_in.as_deref(),
            Some("RSD"),
            "an EUR invoice, an RSD limit"
        );
        let p = NewPayment {
            date: "2026-09-25".into(),
            amount: Some(10000),
            received: Some(1170000),
            received_currency: Some("rsd".into()),
            ..Default::default()
        };
        let paid = saved(
            payments::record(
                &f.vault,
                &file.path,
                &file.revision,
                p,
                NOW,
                day("2026-12-08"),
            )
            .unwrap(),
        );
        let first = &paid.invoice.payments[0];
        assert_eq!(
            (first.received, first.received_currency.as_deref()),
            (Some(1170000), Some("RSD"))
        );

        // In the invoice's own currency it says nothing new: refused.
        let same = NewPayment {
            date: "2026-09-26".into(),
            amount: Some(100),
            received: Some(100),
            received_currency: Some("EUR".into()),
            ..Default::default()
        };
        assert!(
            payments::record(
                &f.vault,
                &paid.path,
                &paid.revision,
                same,
                NOW,
                day("2026-12-08")
            )
            .is_err()
        );

        // Filled in later, or taken back, on a payment already recorded.
        let later = saved(
            payments::set_received(
                &f.vault,
                &paid.path,
                &paid.revision,
                0,
                Some(1180000),
                Some("RSD".into()),
                NOW,
                day("2026-12-08"),
            )
            .unwrap(),
        );
        assert_eq!(later.invoice.payments[0].received, Some(1180000));
        assert_eq!(
            later.invoice.payments[0].amount, 10000,
            "the payment itself stays"
        );
        let cleared = saved(
            payments::set_received(
                &f.vault,
                &later.path,
                &later.revision,
                0,
                None,
                None,
                NOW,
                day("2026-12-08"),
            )
            .unwrap(),
        );
        assert_eq!(cleared.invoice.payments[0].received, None);
        assert!(
            !f.read(&cleared.path).contains("received ="),
            "nothing left in the file"
        );
        assert!(
            payments::set_received(
                &f.vault,
                &cleared.path,
                &cleared.revision,
                5,
                Some(1),
                Some("RSD".into()),
                NOW,
                day("2026-12-08")
            )
            .is_err(),
            "no such payment"
        );
    }

    // scenario: PAY-02
    #[test]
    fn a_part_payment_leaves_the_rest_owed() {
        let f = Fixture::per_client();
        let file = sent(&f);
        let part = saved(pay(&f, &file, "2026-09-20", Some(10000)).unwrap());
        assert_eq!(part.invoice.status, "partially_paid");
        assert_eq!(payments::owed(&part.invoice, 0), 20000);
        assert_eq!(part.owed, 20000, "the editor gets it too");
        let card = list(&f.vault, day("2026-09-21"))
            .unwrap()
            .into_iter()
            .find(|c| c.path == file.path)
            .unwrap();
        assert_eq!(card.owed, 20000);
        let rest = saved(pay(&f, &part, "2026-09-28", Some(20000)).unwrap());
        assert_eq!(rest.invoice.status, "paid");
        assert_eq!(payments::owed(&rest.invoice, 0), 0);
    }

    // scenario: PAY-03
    #[test]
    fn overdue_is_worked_out_and_never_for_a_paid_invoice() {
        let f = Fixture::per_client();
        let file = sent(&f);
        let due = file.invoice.due_date.clone().unwrap();
        assert_eq!(due, "2026-10-02");
        assert!(
            !payments::overdue(&file.invoice, 0, day("2026-10-02")),
            "due today isn't late"
        );
        assert!(payments::overdue(&file.invoice, 0, day("2026-10-03")));
        let card = |on: &str| {
            list(&f.vault, day(on))
                .unwrap()
                .into_iter()
                .find(|c| c.path == file.path)
                .unwrap()
        };
        assert!(card("2026-10-03").overdue);
        assert!(!f.read(&file.path).contains("overdue"), "never stored");
        pay(&f, &file, "2026-10-05", None).unwrap();
        assert!(!card("2026-11-01").overdue);
    }

    // scenario: PAY-04
    #[test]
    fn only_what_is_owed_can_be_paid() {
        let f = Fixture::per_client();
        let draft = f.draft("example-tech", vec![amount_line("A week", 30000)]);
        assert!(pay(&f, &draft, "2026-09-25", None).is_err(), "a draft");
        let issued = f.issued(
            &f.draft("example-tech", vec![amount_line("B", 500)]),
            "2026-09-11",
        );
        let before = f.read(&issued.path);
        assert!(
            pay(&f, &issued, "2026-09-25", None).is_err(),
            "numbered, not sent"
        );
        assert_eq!(f.read(&issued.path), before);

        let file = sent(&f);
        let part = saved(pay(&f, &file, "2026-09-20", Some(20000)).unwrap());
        let before = f.read(&file.path);
        let err = pay(&f, &part, "2026-09-25", Some(15000))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("more than the outstanding amount, 100.00 EUR"),
            "{err}"
        );
        assert!(pay(&f, &part, "25/09/2026", None).is_err(), "not a date");
        assert!(pay(&f, &part, "2026-09-25", Some(0)).is_err(), "nothing");
        assert_eq!(f.read(&file.path), before, "nothing changed");
        // Read before the part payment: the file changed since.
        assert!(matches!(
            pay(&f, &file, "2026-09-25", None).unwrap(),
            InvoiceSave::ChangedOnDisk
        ));
    }

    // scenario: PAY-05
    #[test]
    fn a_payment_recorded_by_mistake_can_be_taken_back() {
        let f = Fixture::per_client();
        let file = sent(&f);
        let paid = saved(pay(&f, &file, "2026-09-25", None).unwrap());
        let back = saved(
            payments::remove(
                &f.vault,
                &paid.path,
                &paid.revision,
                0,
                NOW,
                day("2026-12-08"),
            )
            .unwrap(),
        );
        assert_eq!(back.invoice.status, "sent");
        assert!(back.invoice.payments.is_empty());
        let h = back.invoice.history.last().unwrap();
        assert_eq!(
            (h.event.as_str(), h.detail.as_deref()),
            ("payment_removed", Some("300.00 EUR on 2026-09-25"))
        );
        assert!(
            payments::remove(
                &f.vault,
                &back.path,
                &back.revision,
                0,
                NOW,
                day("2026-12-08")
            )
            .is_err()
        );
    }

    // scenario: PAY-06
    #[test]
    fn a_paid_invoice_stays_locked() {
        let f = Fixture::per_client();
        let paid = saved(pay(&f, &sent(&f), "2026-09-25", None).unwrap());
        let mut inv = paid.invoice.clone();
        inv.lines[0].description = "Changed".into();
        assert!(
            save(
                &f.vault,
                &paid.path,
                inv,
                &paid.revision,
                NOW,
                day("2026-12-09")
            )
            .is_err()
        );
    }
}

mod importing {
    use super::*;
    use crate::invoices::import::{self, ImportRow};

    const CSV: &str = "`,Client,Invoice,Price,Currency,Issue Date,Paid,Description,Period from,Period to\n\
        3,example technologies ltd,,\"1,250.50\",EUR,16/01/2026,✅,Website,,\n\
        2,EXAMPLE TECHNOLOGIES LTD,EX-02/26,300.00,EUR,09/01/2026,,Week 2,05/01/2026,09/01/2026\n\
        1,EXAMPLE TECHNOLOGIES LTD,EX-01/26,300.00,EUR,02/01/2026,2026-01-20,,,\n";

    fn run(f: &Fixture, csv: &str) -> Vec<ImportRow> {
        import::run(&f.vault, f.dir.path(), csv, "Invoices.csv", NOW).unwrap()
    }
    fn files(f: &Fixture) -> Vec<String> {
        let mut out = Vec::new();
        for e in walk(f.dir.path()) {
            out.push(format!(
                "{} {}",
                e.display(),
                fs::read_to_string(&e).unwrap_or_default().len()
            ));
        }
        out.sort();
        out
    }
    fn walk(dir: &Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for e in fs::read_dir(dir).unwrap().flatten() {
            if e.path().is_dir() {
                out.extend(walk(&e.path()));
            } else {
                out.push(e.path());
            }
        }
        out
    }

    // scenario: IMP-01
    #[test]
    fn past_invoices_come_in_sent_with_their_numbers() {
        let f = Fixture::per_client();
        let rows = run(&f, CSV);
        assert!(rows.iter().all(|r| r.problem.is_none()), "{rows:?}");
        let two = load(
            &f.vault,
            "invoices/acme-studio/2026/ex-02-26.toml",
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(two.invoice.status, "sent");
        assert_eq!(two.invoice.issue_date.as_deref(), Some("2026-01-09"));
        assert_eq!(two.invoice.lines[0].description, "Week 2");
        assert_eq!(two.invoice.lines[0].amount, 30000);
        assert_eq!(
            two.invoice.period.as_ref().map(|p| p.start.as_str()),
            Some("2026-01-05")
        );
        let imported = two
            .invoice
            .history
            .iter()
            .find(|h| h.event == "imported")
            .unwrap();
        assert_eq!(imported.detail.as_deref(), Some("Invoices.csv"));
        let next = f.draft("example-tech", vec![amount_line("Next", 100)]);
        assert_eq!(f.preview_number(&next).as_deref(), Some("EX-04/26"));
    }

    // scenario: IMP-10
    #[test]
    fn a_comma_without_quotes_is_refused_not_cut() {
        let f = Fixture::per_client();
        let csv = "Client,Invoice,Price,Currency,Issue Date,Description\n\
            example-tech,,850.50,EUR,2026-04-01,Support, April\n\
            example-tech,,99.00,EUR,2026-04-15,\"Licence, one seat\",,\n";
        let rows = import::check(f.dir.path(), csv, "x.csv", NOW).unwrap();
        assert!(
            rows[0]
                .problem
                .as_deref()
                .unwrap_or_default()
                .contains("needs quotes"),
            "{rows:?}"
        );
        assert!(
            rows[1].problem.is_none(),
            "empty values past the end are fine: {rows:?}"
        );
        assert_eq!(rows[1].description, "Licence, one seat");
    }

    // scenario: IMP-09
    #[test]
    fn importing_the_same_file_again_brings_nothing_in_twice() {
        let f = Fixture::per_client();
        run(&f, CSV);
        let again = run(&f, CSV);
        let problems: Vec<&str> = again.iter().filter_map(|r| r.problem.as_deref()).collect();
        assert_eq!(problems.len(), 3, "{again:?}");
        assert!(
            problems.iter().any(|p| p.starts_with(
                "Looks like EX-03/26, in the vault already: same client, day and amount."
            )),
            "{problems:?}"
        );
        // Another amount on the same day is another invoice.
        let other =
            "Client,Invoice,Price,Currency,Issue Date\nexample-tech,,99.00,EUR,16/01/2026\n";
        let rows = run(&f, other);
        assert!(rows[0].problem.is_none(), "{rows:?}");
    }

    // scenario: IMP-02
    #[test]
    fn paid_ones_come_in_paid() {
        let f = Fixture::per_client();
        run(&f, CSV);
        let one = load(
            &f.vault,
            "invoices/acme-studio/2026/ex-01-26.toml",
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(one.invoice.status, "paid");
        assert_eq!(one.invoice.payments[0].date, "2026-01-20");
        assert_eq!(one.invoice.payments[0].note, None);
        let three = load(
            &f.vault,
            "invoices/acme-studio/2026/ex-03-26.toml",
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(three.invoice.status, "paid");
        assert_eq!(three.invoice.payments[0].date, "2026-01-16");
        assert_eq!(three.invoice.payments[0].amount, 125050);
        assert!(
            three.invoice.payments[0]
                .note
                .as_deref()
                .unwrap_or("")
                .contains("isn't known")
        );
    }

    // scenario: IMP-03
    #[test]
    fn a_check_shows_the_numbers_and_changes_nothing() {
        let f = Fixture::per_client();
        let before = files(&f);
        let rows = import::check(f.dir.path(), CSV, "Invoices.csv", NOW).unwrap();
        assert_eq!(
            rows.iter().map(|r| r.given.as_deref()).collect::<Vec<_>>(),
            [Some("EX-03/26"), Some("EX-02/26"), Some("EX-01/26")],
            "in the file's order"
        );
        assert_eq!(files(&f), before);
    }

    // scenario: IMP-04
    #[test]
    fn a_row_that_cant_come_in_is_skipped_with_the_reason() {
        let f = Fixture::per_client();
        let csv = "Client,Invoice,Price,Currency,Issue Date\n\
            Nobody Ltd,NB-01/26,100,EUR,02/01/2026\n\
            EXAMPLE TECHNOLOGIES LTD,EX-01/26,100,EUR,31/02/2026\n\
            EXAMPLE TECHNOLOGIES LTD,EX-01/26,abc,EUR,02/01/2026\n\
            EXAMPLE TECHNOLOGIES LTD,EX-01/26,100.00,EUR,02/01/2026\n";
        let rows = run(&f, csv);
        let problems: Vec<_> = rows
            .iter()
            .map(|r| r.problem.clone().unwrap_or_default())
            .collect();
        assert!(
            problems[0].contains("No client called \"Nobody Ltd\""),
            "{problems:?}"
        );
        assert!(problems[1].contains("isn't a date"), "{problems:?}");
        assert!(problems[2].contains("isn't an amount"), "{problems:?}");
        assert_eq!(rows[3].given.as_deref(), Some("EX-01/26"));
        let again = run(&f, csv);
        assert!(
            again[3]
                .problem
                .as_deref()
                .unwrap_or("")
                .contains("in the vault already"),
            "{again:?}"
        );
    }

    // scenario: IMP-05
    #[test]
    fn a_row_without_a_number_gets_the_next_one() {
        let f = Fixture::per_client();
        let rows = run(&f, CSV);
        assert_eq!(rows[0].number, "");
        assert_eq!(rows[0].given.as_deref(), Some("EX-03/26"));
    }

    // scenario: IMP-06
    #[test]
    fn a_number_that_doesnt_fit_the_series_is_refused() {
        let f = Fixture::per_client();
        run(&f, CSV);
        let before = files(&f);
        let rows = run(
            &f,
            "Client,Invoice,Price,Currency,Issue Date\nEXAMPLE TECHNOLOGIES LTD,EX-07/26,100,EUR,20/01/2026\n",
        );
        let p = rows[0].problem.clone().unwrap_or_default();
        assert!(p.contains("numbered EX-04/26, not EX-07/26"), "{p}");
        assert_eq!(files(&f), before, "nothing numbered, no draft left");
    }
}

// scenario: TAX-11
#[test]
fn a_company_has_one_code_for_clients_at_home_and_one_for_abroad() {
    let f = Fixture::new();
    f.edit(
        "identities/acme-studio/identity.toml",
        "tax_abroad = \"rs-services-abroad\"\n",
        "tax = \"rs-not-vat-registered\"\ntax_abroad = \"rs-services-abroad\"\n",
    );
    f.put(
        "clients/home.toml",
        "name = \"Home Client\"\ncountry = \"rs\"\nidentity = \"acme-studio\"\ncurrency = \"RSD\"\n",
    );
    f.put(
        "clients/nowhere.toml",
        "name = \"No Country\"\nidentity = \"acme-studio\"\ncurrency = \"RSD\"\n",
    );
    let code = |client: &str| {
        let d = f.draft(client, vec![amount_line("Work", 100)]);
        d.computed.lines[0].tax.as_ref().map(|t| t.code.clone())
    };
    assert_eq!(code("home").as_deref(), Some("rs-not-vat-registered"));
    assert_eq!(code("nowhere").as_deref(), Some("rs-not-vat-registered"));
    assert_eq!(code("example-tech").as_deref(), Some("rs-services-abroad"));
    // A client's own code still wins over the company's.
    f.edit(
        "clients/example-tech.toml",
        "country = \"GB\"\n",
        "country = \"GB\"\ntax = \"rs-standard\"\n",
    );
    assert_eq!(code("example-tech").as_deref(), Some("rs-standard"));
    // Without an abroad code, every client gets the home one, as before.
    f.edit(
        "identities/acme-studio/identity.toml",
        "tax_abroad = \"rs-services-abroad\"\n",
        "",
    );
    f.edit("clients/example-tech.toml", "tax = \"rs-standard\"\n", "");
    assert_eq!(
        code("example-tech").as_deref(),
        Some("rs-not-vat-registered")
    );
}

// scenario: TAX-12
#[test]
fn one_code_for_a_whole_invoice_except_a_line_with_its_own() {
    let f = Fixture::new();
    let d = f.draft(
        "example-tech",
        vec![
            amount_line("Work", 100),
            taxed("rs-not-vat-registered", 50),
            amount_line("More", 10),
        ],
    );
    let mut inv = d.invoice.clone();
    inv.tax = Some("rs-standard".into());
    let d = saved(save(&f.vault, &d.path, inv, &d.revision, NOW, day("2026-12-08")).unwrap());
    let codes: Vec<_> = d
        .computed
        .lines
        .iter()
        .map(|l| l.tax.as_ref().map(|t| t.code.clone()).unwrap_or_default())
        .collect();
    assert_eq!(
        codes,
        ["rs-standard", "rs-not-vat-registered", "rs-standard"]
    );
    // Above the company's and the client's codes.
    f.edit(
        "clients/example-tech.toml",
        "country = \"GB\"\n",
        "country = \"GB\"\ntax = \"rs-not-vat-registered\"\n",
    );
    let d = load(&f.vault, &d.path, day("2026-12-08")).unwrap();
    assert_eq!(
        d.computed.lines[0].tax.as_ref().unwrap().code,
        "rs-standard"
    );
    assert!(f.read(&d.path).contains("tax = \"rs-standard\""));
    // And above a service's.
    f.edit(
        "services.toml",
        "slug = \"software-development\"\n",
        "slug = \"software-development\"\ntax = \"rs-not-vat-registered\"\n",
    );
    let mut inv = d.invoice.clone();
    inv.lines[0].service = Some("software-development".into());
    let d = saved(save(&f.vault, &d.path, inv, &d.revision, NOW, day("2026-12-08")).unwrap());
    assert_eq!(
        d.computed.lines[0].tax.as_ref().unwrap().code,
        "rs-standard"
    );
}

mod bank_import {
    use std::collections::BTreeMap;

    use super::*;
    use crate::invoices::bank::{self, BankRow, Columns};

    /// A sent invoice of `amount` cents for Example Tech, numbered EX-01/26 on.
    fn sent(f: &Fixture, amount: i64) -> InvoiceFile {
        let draft = f.draft("example-tech", vec![amount_line("Work", amount)]);
        let one = FirstNumber {
            seq: 1,
            pattern: "{{prefix}}-{{seq}}/{{yy}}".into(),
            seq_padding: Some(2),
        };
        let go = |first| {
            send(
                &f.vault,
                &draft.path,
                &draft.revision,
                first,
                NOW,
                day("2026-12-01"),
                &|_| Ok(None),
            )
            .unwrap()
        };
        match go(None) {
            IssueResult::Issued { file } => *file,
            IssueResult::Needs { .. } => match go(Some(&one)) {
                IssueResult::Issued { file } => *file,
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    /// EX-01/26 (100.00, paid), EX-02/26 (300.00), EX-03/26 (450.00), EX-04/26 (1,000.00).
    fn four(f: &Fixture) -> Vec<InvoiceFile> {
        let one = sent(f, 10000);
        payments::record(
            &f.vault,
            &one.path,
            &one.revision,
            payments::NewPayment {
                date: "2026-12-02".into(),
                amount: None,
                ..Default::default()
            },
            NOW,
            day("2026-12-08"),
        )
        .unwrap();
        let rest: Vec<_> = [30000, 45000, 100000].iter().map(|a| sent(f, *a)).collect();
        let numbers: Vec<_> = rest
            .iter()
            .map(|i| i.invoice.number.clone().unwrap())
            .collect();
        assert_eq!(numbers, ["EX-02/26", "EX-03/26", "EX-04/26"]);
        rest
    }

    const STATEMENT: &str = "Izvod za decembar;;;;\n\
        Datum;Nalogodavac;Svrha plaćanja;Duguje;Potražuje\n\
        05.12.2026;Example Technologies Ltd;Faktura EX 02 26;;300,00\n\
        06.12.2026;EXAMPLE TECHNOLOGIES LTD;Payment December;;450,00\n\
        07.12.2026;Office rent;Rent;120,00;\n";

    fn read(
        f: &Fixture,
        text: &[u8],
        columns: Option<Columns>,
        choices: &BTreeMap<u32, Vec<String>>,
    ) -> bank::Statement {
        bank::read(
            &f.vault,
            text,
            "Statement-Dec.csv",
            columns,
            choices,
            day("2026-12-08"),
        )
        .unwrap()
    }

    fn pays(rows: &[BankRow], line: u32) -> &BankRow {
        rows.iter().find(|r| r.line == line).unwrap()
    }

    // scenario: PAY-17
    #[test]
    fn a_statements_payments_are_matched_to_invoices() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let s = read(&f, STATEMENT.as_bytes(), None, &BTreeMap::new());
        assert_eq!(s.rows.len(), 2, "{:?}", s.rows);
        let first = pays(&s.rows, 3);
        assert_eq!(first.invoice(), Some(inv[0].path.as_str()));
        assert_eq!(
            (first.how.as_deref(), first.pays()),
            (Some("number"), 30000)
        );
        let second = pays(&s.rows, 4);
        assert_eq!(second.invoice(), Some(inv[1].path.as_str()));
        assert_eq!(second.how.as_deref(), Some("amount"));
        assert_eq!(
            (
                second.date.as_str(),
                second.amount,
                second.currency.as_str()
            ),
            ("2026-12-06", 45000, "EUR")
        );
        // Nothing is recorded by reading.
        let now = load(&f.vault, &inv[0].path, day("2026-12-08")).unwrap();
        assert_eq!(now.owed, 30000);
        assert!(
            s.open
                .iter()
                .any(|o| o.number == "EX-04/26" && o.owed == 100000)
        );
        assert!(!s.open.iter().any(|o| o.number == "EX-01/26"));
    }

    // scenario: PAY-18
    #[test]
    fn the_columns_are_found_or_chosen() {
        let f = Fixture::per_client();
        four(&f);
        let s = read(&f, STATEMENT.as_bytes(), None, &BTreeMap::new());
        let c = &s.columns;
        assert_eq!(
            (
                c.date,
                c.payer,
                c.text.clone(),
                c.credit,
                c.amount,
                c.date_order.as_str()
            ),
            (Some(0), Some(1), vec![2], Some(4), None, "dmy")
        );
        assert_eq!(s.headers[2], "Svrha plaćanja");
        // The same file from a bank that writes Windows-1250.
        let mut legacy = Vec::new();
        for ch in STATEMENT.chars() {
            match ch {
                'ć' => legacy.push(0xE6),
                'ž' => legacy.push(0x9E),
                _ => legacy.extend(ch.to_string().as_bytes()),
            }
        }
        let s = read(&f, &legacy, None, &BTreeMap::new());
        assert_eq!(s.headers[2], "Svrha plaćanja");
        assert_eq!(s.rows.len(), 2);

        // Columns it can't name are chosen, and the rows read again.
        let odd = "When,Money,What\n12/05/2026,\"1,450.00\",EX-04/26\n";
        let s = read(&f, odd.as_bytes(), None, &BTreeMap::new());
        assert!(s.rows.is_empty() && s.problem.is_some(), "{s:?}");
        let chosen = Columns {
            date: Some(0),
            amount: Some(1),
            text: vec![2],
            date_order: "mdy".into(),
            account_currency: "EUR".into(),
            ..s.columns.clone()
        };
        let s = read(&f, odd.as_bytes(), Some(chosen), &BTreeMap::new());
        let row = pays(&s.rows, 2);
        assert_eq!((row.date.as_str(), row.amount), ("2026-12-05", 145000));
        assert_eq!(row.problem, None);

        // A date that can only be month first makes the whole file month first.
        let us = "Date,Amount,Description\n12/05/2026,10.00,a\n12/25/2026,20.00,b\n";
        let s = read(&f, us.as_bytes(), None, &BTreeMap::new());
        assert_eq!(s.columns.date_order, "mdy");
        assert_eq!(pays(&s.rows, 2).date, "2026-12-05");
    }

    // scenario: PAY-19
    #[test]
    fn i_check_and_record_the_payments() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let choices = BTreeMap::from([(4, Vec::new())]);
        let s = read(&f, STATEMENT.as_bytes(), None, &choices);
        assert_eq!(pays(&s.rows, 4).invoice(), None);
        let done = bank::record(
            &f.vault,
            STATEMENT.as_bytes(),
            "Statement-Dec.csv",
            None,
            &choices,
            NOW,
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(done.recorded, 1, "{done:?}");
        let two = load(&f.vault, &inv[0].path, day("2026-12-08")).unwrap();
        assert_eq!(two.invoice.status, "paid");
        let p = &two.invoice.payments[0];
        assert_eq!(
            (
                p.date.as_str(),
                p.amount,
                p.method.as_deref(),
                p.note.as_deref()
            ),
            ("2026-12-05", 30000, Some("bank"), Some("Faktura EX 02 26"))
        );
        assert!(two.invoice.history.iter().any(|h| h.event == "paid"));
        assert_eq!(
            load(&f.vault, &inv[1].path, day("2026-12-08"))
                .unwrap()
                .owed,
            45000
        );
    }

    // scenario: PAY-20
    #[test]
    fn the_statement_is_kept_as_the_proof() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let done = bank::record(
            &f.vault,
            STATEMENT.as_bytes(),
            "Statement-Dec.csv",
            None,
            &BTreeMap::new(),
            NOW,
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(done.recorded, 2);
        assert_eq!(done.proof, "payments/2026/Statement-Dec.csv");
        assert_eq!(f.read("payments/2026/Statement-Dec.csv"), STATEMENT);
        let two = load(&f.vault, &inv[0].path, day("2026-12-08")).unwrap();
        assert_eq!(
            two.invoice.payments[0].proof.as_deref(),
            Some("payments/2026/Statement-Dec.csv")
        );
        // Another statement of the same name doesn't replace it.
        let other = STATEMENT
            .replace("300,00", "1.000,00")
            .replace("EX 02 26", "EX-04/26");
        let done = bank::record(
            &f.vault,
            other.as_bytes(),
            "Statement-Dec.csv",
            None,
            &BTreeMap::new(),
            NOW,
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(done.proof, "payments/2026/Statement-Dec-2.csv");
        assert_eq!(f.read("payments/2026/Statement-Dec.csv"), STATEMENT);
    }

    // scenario: PAY-21
    #[test]
    fn a_statement_imported_again_records_nothing_twice() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let go = |text: &str| {
            bank::record(
                &f.vault,
                text.as_bytes(),
                "Statement-Dec.csv",
                None,
                &BTreeMap::new(),
                NOW,
                day("2026-12-08"),
            )
            .unwrap()
        };
        assert_eq!(go(STATEMENT).recorded, 2);
        let s = read(&f, STATEMENT.as_bytes(), None, &BTreeMap::new());
        assert_eq!(pays(&s.rows, 3).already.as_deref(), Some("EX-02/26"));
        assert_eq!(pays(&s.rows, 4).already.as_deref(), Some("EX-03/26"));
        assert_eq!(go(STATEMENT).recorded, 0);
        assert_eq!(
            load(&f.vault, &inv[0].path, day("2026-12-08"))
                .unwrap()
                .invoice
                .payments
                .len(),
            1
        );

        // More than is owed: what is owed is recorded, and the row says how much more came.
        let more = "Datum;Svrha;Potražuje\n08.12.2026;EX-04/26;1.050,00\n";
        let s = read(&f, more.as_bytes(), None, &BTreeMap::new());
        let row = pays(&s.rows, 2);
        assert_eq!(row.pays(), 100000);
        assert!(
            row.note
                .as_deref()
                .unwrap_or_default()
                .contains("50.00 EUR more"),
            "{row:?}"
        );
        // A second row for an invoice the first pays in full is left.
        let twice =
            "Datum;Svrha;Potražuje\n08.12.2026;EX-04/26;1.000,00\n09.12.2026;EX-04/26;1.000,00\n";
        let s = read(&f, twice.as_bytes(), None, &BTreeMap::new());
        assert_eq!(pays(&s.rows, 2).pays(), 100000);
        assert_eq!(pays(&s.rows, 3).invoice(), None);
        assert!(
            pays(&s.rows, 3)
                .problem
                .as_deref()
                .unwrap_or_default()
                .contains("EX-04/26"),
            "{:?}",
            s.rows
        );
    }

    // scenario: PAY-22
    #[test]
    fn money_in_another_currency_pays_an_invoice_in_full() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let text =
            "Datum;Svrha;Potražuje;Valuta\n08.12.2026;Uplata po fakturi EX-04/26;117.250,00;RSD\n";
        let s = read(&f, text.as_bytes(), None, &BTreeMap::new());
        let row = pays(&s.rows, 2);
        assert_eq!(row.invoice(), Some(inv[2].path.as_str()));
        assert_eq!(
            (row.pays(), row.received, row.received_currency.as_deref()),
            (100000, Some(11725000), Some("RSD"))
        );
        // No number, another currency: no match by amount.
        let text = "Datum;Svrha;Potražuje;Valuta\n08.12.2026;Uplata;300,00;RSD\n";
        assert_eq!(
            pays(&read(&f, text.as_bytes(), None, &BTreeMap::new()).rows, 2).invoice(),
            None
        );

        let text =
            "Datum;Svrha;Potražuje;Valuta\n08.12.2026;Uplata po fakturi EX-04/26;117.250,00;RSD\n";
        bank::record(
            &f.vault,
            text.as_bytes(),
            "rsd.csv",
            None,
            &BTreeMap::new(),
            NOW,
            day("2026-12-08"),
        )
        .unwrap();
        let four = load(&f.vault, &inv[2].path, day("2026-12-08")).unwrap();
        assert_eq!(four.invoice.status, "paid");
        let p = &four.invoice.payments[0];
        assert_eq!(
            (p.amount, p.received, p.received_currency.as_deref()),
            (100000, Some(11725000), Some("RSD"))
        );
    }

    fn parts(row: &BankRow) -> Vec<(&str, i64)> {
        row.parts
            .iter()
            .map(|p| (p.number.as_str(), p.pays))
            .collect()
    }

    // scenario: PAY-23
    #[test]
    fn one_payment_that_names_several_invoices_pays_them_all() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let text = "Datum;Svrha;Potražuje\n08.12.2026;EX-02/26, EX-03/26;800,00\n";
        let s = read(&f, text.as_bytes(), None, &BTreeMap::new());
        let row = pays(&s.rows, 2);
        assert_eq!(row.problem, None, "{row:?}");
        assert_eq!(parts(row), [("EX-02/26", 30000), ("EX-03/26", 45000)]);
        assert_eq!(row.how.as_deref(), Some("number"));
        assert!(
            row.note
                .as_deref()
                .unwrap_or_default()
                .contains("50.00 EUR more"),
            "{row:?}"
        );
        let go = || {
            bank::record(
                &f.vault,
                text.as_bytes(),
                "split.csv",
                None,
                &BTreeMap::new(),
                NOW,
                day("2026-12-08"),
            )
            .unwrap()
        };
        assert_eq!(go().recorded, 2);
        for (i, want) in [(0, 30000), (1, 45000)] {
            let now = load(&f.vault, &inv[i].path, day("2026-12-08")).unwrap();
            assert_eq!(now.invoice.status, "paid");
            let p = &now.invoice.payments[0];
            assert_eq!(
                (p.amount, p.proof.as_deref()),
                (want, Some("payments/2026/split.csv"))
            );
        }
        let s = read(&f, text.as_bytes(), None, &BTreeMap::new());
        assert_eq!(
            pays(&s.rows, 2).already.as_deref(),
            Some("EX-02/26 and EX-03/26")
        );
        assert_eq!(go().recorded, 0);
    }

    // scenario: PAY-24
    #[test]
    fn one_payment_of_what_a_client_owes_on_several_invoices_pays_them() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let text = "Datum;Nalogodavac;Svrha;Potražuje\n\
            08.12.2026;Example Technologies Ltd;December;750,00\n\
            08.12.2026;Someone Else;December;750,00\n";
        let s = read(&f, text.as_bytes(), None, &BTreeMap::new());
        let row = pays(&s.rows, 2);
        assert_eq!(parts(row), [("EX-02/26", 30000), ("EX-03/26", 45000)]);
        assert_eq!(row.how.as_deref(), Some("amount"));
        // Another payer's money isn't theirs.
        assert!(pays(&s.rows, 3).parts.is_empty(), "{:?}", s.rows);

        // Recorded, then read again: already recorded on both.
        let one = "Datum;Nalogodavac;Svrha;Potražuje\n\
            08.12.2026;Example Technologies Ltd;December;750,00\n";
        let done = bank::record(
            &f.vault,
            one.as_bytes(),
            "sum.csv",
            None,
            &BTreeMap::new(),
            NOW,
            day("2026-12-08"),
        )
        .unwrap();
        assert_eq!(done.recorded, 2);
        let s = read(&f, one.as_bytes(), None, &BTreeMap::new());
        assert_eq!(
            pays(&s.rows, 2).already.as_deref(),
            Some("EX-02/26 and EX-03/26")
        );
        assert_eq!(
            load(&f.vault, &inv[2].path, day("2026-12-08"))
                .unwrap()
                .owed,
            100000
        );

        // Two sets of their invoices add up to it: neither is picked.
        let f = Fixture::per_client();
        four(&f);
        sent(&f, 15000);
        sent(&f, 60000);
        let s = read(&f, text.as_bytes(), None, &BTreeMap::new());
        assert!(pays(&s.rows, 2).parts.is_empty(), "{:?}", s.rows);
    }

    // scenario: PAY-25
    #[test]
    fn i_set_a_payment_to_pay_more_invoices() {
        let f = Fixture::per_client();
        let inv = four(&f);
        let text = "Datum;Svrha;Potražuje\n08.12.2026;December;500,00\n";
        let both = BTreeMap::from([(2, vec![inv[0].path.clone(), inv[1].path.clone()])]);
        let s = read(&f, text.as_bytes(), None, &both);
        let row = pays(&s.rows, 2);
        assert_eq!(parts(row), [("EX-02/26", 30000), ("EX-03/26", 20000)]);
        assert_eq!(
            (row.how.as_deref(), row.note.as_deref()),
            (Some("chosen"), None)
        );
        // Taken off again.
        let one = BTreeMap::from([(2, vec![inv[0].path.clone()])]);
        let s = read(&f, text.as_bytes(), None, &one);
        assert_eq!(parts(pays(&s.rows, 2)), [("EX-02/26", 30000)]);
        // Money in another currency pays one invoice only.
        let rsd = "Datum;Svrha;Potražuje;Valuta\n08.12.2026;December;117.250,00;RSD\n";
        let s = read(&f, rsd.as_bytes(), None, &both);
        let row = pays(&s.rows, 2);
        assert!(
            row.problem
                .as_deref()
                .unwrap_or_default()
                .contains("one invoice only"),
            "{row:?}"
        );
        assert_eq!(row.parts.len(), 2);
        assert!(!row.parts.iter().any(|p| p.pays > 0));
    }

    #[test]
    fn amounts_and_dates_in_the_forms_banks_write() {
        for (text, want) in [
            ("1.234,56", Some(123456)),
            ("1,234.56", Some(123456)),
            ("1 234,5", Some(123450)),
            ("300", Some(30000)),
            ("1,234", Some(123400)),
            ("-12,00", Some(-1200)),
            ("(12.00)", Some(-1200)),
            ("EUR 12.00", Some(1200)),
            ("twelve", None),
        ] {
            assert_eq!(bank::amount(text, "EUR"), want, "{text}");
        }
        for (text, order, want) in [
            ("05.12.2026", "dmy", "2026-12-05"),
            ("05.12.2026.", "dmy", "2026-12-05"),
            ("12/05/2026", "mdy", "2026-12-05"),
            ("2026-12-05", "dmy", "2026-12-05"),
            ("20261205", "dmy", "2026-12-05"),
            ("5.12.2026 10:33", "dmy", "2026-12-05"),
        ] {
            assert_eq!(
                bank::date(text, order).map(|d| d.to_string()).as_deref(),
                Some(want),
                "{text}"
            );
        }
    }
}
