use chrono::NaiveDate;

use super::*;

fn ctx() -> Context {
    let mut c = Context::new(Use::Text);
    c.set("client.name", Value::Text("Example Ltd".into()));
    c.set("seq", Value::Int(7));
    c.set("period.start", Value::Date(day(2026, 9, 1)));
    c
}

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn kinds(r: &Rendered) -> Vec<(String, WarningKind)> {
    r.warnings
        .iter()
        .map(|w| (w.placeholder.clone(), w.kind.clone()))
        .collect()
}

#[test]
fn text_without_placeholders_is_unchanged() {
    let r = ctx().render("Plain text, ünïcode { and } and }} too");
    assert_eq!(r.text, "Plain text, ünïcode { and } and }} too");
    assert!(r.warnings.is_empty());
}

#[test]
fn placeholders_take_their_values_with_or_without_spaces() {
    let r = ctx().render("For {{client.name}} ({{ seq }})");
    assert_eq!(r.text, "For Example Ltd (7)");
    assert!(r.warnings.is_empty());
}

// scenario: PH-02
#[test]
fn a_missing_value_leaves_a_gap_and_a_warning() {
    let mut c = ctx();
    c.known("client.custom.po_number");
    let r = c.render("PO {{client.custom.po_number}}.");
    assert_eq!(r.text, "PO .");
    assert_eq!(
        kinds(&r),
        vec![("client.custom.po_number".into(), WarningKind::Missing)]
    );
}

#[test]
fn an_unknown_placeholder_is_named_in_the_warning() {
    let r = ctx().render("[{{clinet.name}}]");
    assert_eq!(r.text, "[]");
    assert_eq!(
        kinds(&r),
        vec![("clinet.name".into(), WarningKind::Unknown)]
    );
}

// scenario: PH-06
#[test]
fn filters_format_values_and_default_fills_a_gap_without_warning() {
    let r = ctx().render(
        r#"{{seq | pad:3}} {{client.custom.ref | default:"none"}} {{client.name | upper}}"#,
    );
    assert_eq!(r.text, "007 none EXAMPLE LTD");
    assert!(r.warnings.is_empty());
    let r = ctx().render("{{client.name | lower | slug}} {{client.name|slug}}");
    assert_eq!(r.text, "example-ltd example-ltd");
}

#[test]
fn padding_never_cuts_a_longer_number() {
    let mut c = ctx();
    c.set("seq", Value::Int(1234));
    assert_eq!(c.render("{{seq | pad:2}}").text, "1234");
    c.set("seq", Value::Text("01".into()));
    assert_eq!(c.render("{{seq | pad:3}}").text, "001");
}

#[test]
fn an_unknown_filter_is_skipped_with_a_warning() {
    let r = ctx().render("{{client.name | shout}}");
    assert_eq!(r.text, "Example Ltd");
    assert_eq!(
        kinds(&r),
        vec![(
            "client.name".into(),
            WarningKind::UnknownFilter {
                filter: "shout".into()
            }
        )]
    );
}

#[test]
fn a_filter_given_the_wrong_kind_of_argument_warns() {
    let r = ctx().render("{{seq | pad:x}}");
    assert_eq!(r.text, "7");
    assert_eq!(r.warnings.len(), 1);
    assert!(matches!(r.warnings[0].kind, WarningKind::BadFilter { .. }));
}

#[test]
fn an_unclosed_placeholder_stays_as_text_with_a_warning() {
    let r = ctx().render("Hi {{client.name");
    assert_eq!(r.text, "Hi {{client.name");
    assert_eq!(
        kinds(&r),
        vec![("client.name".into(), WarningKind::Unclosed)]
    );
}

#[test]
fn a_backslash_keeps_braces_literal() {
    let r = ctx().render(r"Write \{{client.name}} to get {{client.name}}");
    assert_eq!(r.text, "Write {{client.name}} to get Example Ltd");
    assert!(r.warnings.is_empty());
}

#[test]
fn a_value_that_looks_like_a_placeholder_is_not_rendered_again() {
    let mut c = ctx();
    c.set("client.name", Value::Text("{{seq}} Ltd".into()));
    assert_eq!(c.render("{{client.name}}").text, "{{seq}} Ltd");
}

#[test]
fn quoted_arguments_may_hold_pipes_colons_and_quotes() {
    let r = ctx().render(r#"{{client.custom.x | default:"a | b: \"c\""}}"#);
    assert_eq!(r.text, r#"a | b: "c""#);
    assert!(r.warnings.is_empty());
}

fn dated(format: &str, language: &str) -> Context {
    let mut c = ctx();
    c.dates(format, language);
    c
}

#[test]
fn dates_print_in_the_context_format_or_iso() {
    assert_eq!(ctx().render("{{period.start}}").text, "2026-09-01");
    assert_eq!(
        dated("DD/MM/YYYY", "en").render("{{period.start}}").text,
        "01/09/2026"
    );
    assert_eq!(
        dated("D.M.YY", "en").render("{{period.start}}").text,
        "1.9.26"
    );
}

#[test]
fn every_date_token_and_literal_text() {
    let c = dated("YYYY", "en");
    let r =
        c.render(r#"{{period.start | date:"dddd ddd D DD M MM MMM MMMM YY YYYY [Day D of] W"}}"#);
    assert_eq!(
        r.text,
        "Tuesday Tue 1 01 9 09 Sep September 26 2026 Day D of W"
    );
    assert!(r.warnings.is_empty());
}

// scenario: PH-03
#[test]
fn month_and_day_names_in_serbian() {
    let r =
        dated("D. MMMM YYYY", "sr").render("{{period.start}}, {{period.start | date:\"dddd\"}}");
    assert_eq!(r.text, "1. septembar 2026, utorak");
    assert!(r.warnings.is_empty());
    let r = dated("MMM", "sr-Latn").render("{{period.start}}");
    assert_eq!(r.text, "sep");
}

#[test]
fn a_language_without_names_prints_english_with_a_warning() {
    let r = dated("D MMMM", "de").render("{{period.start}}");
    assert_eq!(r.text, "1 September");
    assert_eq!(
        kinds(&r),
        vec![(
            "period.start".into(),
            WarningKind::Language {
                language: "de".into()
            }
        )]
    );
    // Numbers only: no names needed, so no warning.
    assert!(
        dated("DD.MM.YYYY", "de")
            .render("{{period.start}}")
            .warnings
            .is_empty()
    );
}

#[test]
fn a_date_filter_reads_iso_text_and_warns_on_anything_else() {
    let mut c = ctx();
    c.set("client.custom.start", Value::Text("2027-01-31".into()));
    assert_eq!(
        c.render(r#"{{client.custom.start | date:"D/M"}}"#).text,
        "31/1"
    );
    let r = c.render(r#"{{client.name | date:"D/M"}}"#);
    assert_eq!(r.text, "Example Ltd");
    assert!(matches!(r.warnings[0].kind, WarningKind::BadFilter { .. }));
}

#[test]
fn amounts_print_with_the_currency_digits_and_language() {
    let mut c = ctx();
    c.set("total", Value::Money(123_450, "EUR".into()));
    assert_eq!(c.render("{{total}}").text, "1,234.50 EUR");
    c.set("total", Value::Money(150_000, "JPY".into()));
    assert_eq!(c.render("{{total}}").text, "150,000 JPY");
    c.set("total", Value::Money(5, "KWD".into()));
    assert_eq!(c.render("{{total}}").text, "0.005 KWD");
    c.dates("YYYY-MM-DD", "sr");
    c.set("total", Value::Money(800_000_000, "RSD".into()));
    assert_eq!(c.render("{{total}}").text, "8.000.000,00 RSD");
}

mod from_records {
    use super::super::*;
    use super::day;
    use crate::model::{Client, CustomField, Identity, Numbering, VaultSettings};

    fn field(label: &str, key: Option<&str>, value: &str) -> CustomField {
        CustomField {
            key: key.map(Into::into),
            label: label.into(),
            value: value.into(),
            ..Default::default()
        }
    }

    fn records() -> (VaultSettings, Identity, Client, InvoiceFacts) {
        let settings = VaultSettings {
            date_format: Some("DD/MM/YYYY".into()),
            language: Some("en".into()),
            ..Default::default()
        };
        let identity = Identity {
            name: "Acme Studio".into(),
            numbering: Some(Numbering {
                prefix: Some("AS".into()),
                scope: Some("client".into()),
                ..Default::default()
            }),
            custom: vec![field("VAT office", None, "Novi Sad")],
            ..Default::default()
        };
        let client = Client {
            name: "Example Ltd".into(),
            numbering: Some(Numbering {
                prefix: Some("AP".into()),
                ..Default::default()
            }),
            custom: vec![field("PO number", Some("po"), "PO-88231")],
            ..Default::default()
        };
        let invoice = InvoiceFacts {
            number: Some("AP-01/27".into()),
            seq: Some(1),
            seq_padding: 2,
            issue_date: Some(day(2027, 1, 10)),
            due_date: Some(day(2027, 1, 31)),
            total: Some((30_000, "EUR".into())),
            prefix: None,
            custom: vec![field("Order date", Some("ordered"), "2026-12-30")],
            owed: None,
            snapshot: None,
        };
        (settings, identity, client, invoice)
    }

    fn render(
        text: &str,
        edit: impl FnOnce(&mut VaultSettings, &mut Identity, &mut Client),
    ) -> Rendered {
        let (mut s, mut i, mut c, inv) = records();
        edit(&mut s, &mut i, &mut c);
        let facts = Facts {
            settings: &s,
            identity: Some(("acme-studio", &i)),
            client: Some(("example-ltd", &c)),
            invoice: Some(&inv),
            period: Some((day(2026, 12, 1), day(2026, 12, 31))),
            vault_dir: None,
        };
        facts.context(Use::Text).render(text)
    }

    // scenario: PH-01
    #[test]
    fn records_fill_the_placeholders() {
        let r = render(
            "Invoice for {{client.name}} ({{client.slug}}) from {{identity.name}} ({{identity.slug}}, {{identity.prefix}})",
            |_, _, _| {},
        );
        assert_eq!(
            r.text,
            "Invoice for Example Ltd (example-ltd) from Acme Studio (acme-studio, AS)"
        );
        assert!(r.warnings.is_empty());
    }

    #[test]
    fn invoice_and_period_placeholders() {
        let r = render(
            "{{invoice.number}} {{invoice.number_slug}} {{seq}} {{year}} {{yy}} | {{invoice.issue_date}} {{invoice.due_date}} {{total}} | {{period.start}}–{{period.end}} {{period.month}} w{{period.week}} {{period.year}}",
            |_, _, _| {},
        );
        assert_eq!(
            r.text,
            "AP-01/27 ap-01-27 01 2027 27 | 10/01/2027 31/01/2027 300.00 EUR | 01/12/2026–31/12/2026 December 2026 w49 2026"
        );
        assert!(r.warnings.is_empty());
    }

    // scenario: PH-07
    #[test]
    fn number_parts_follow_the_series() {
        let pattern = "{{prefix}}-{{seq}}/{{yy}}";
        assert_eq!(render(pattern, |_, _, _| {}).text, "AP-01/27");
        // Counting per company: the company's prefix.
        let r = render(pattern, |_, i, _| {
            i.numbering.as_mut().unwrap().scope = Some("identity".into())
        });
        assert_eq!(r.text, "AS-01/27");
        // The client may choose its own counter even when the company counts for all.
        let r = render(pattern, |_, i, c| {
            i.numbering.as_mut().unwrap().scope = Some("identity".into());
            c.numbering.as_mut().unwrap().scope = Some("client".into());
        });
        assert_eq!(r.text, "AP-01/27");
        assert_eq!(
            render("{{prefix}}-{{seq | pad:3}}", |_, _, _| {}).text,
            "AP-001"
        );
    }

    // scenario: PH-04
    #[test]
    fn custom_fields_by_key_or_by_label() {
        let r = render(
            "{{identity.custom.vat_office}} {{client.custom.po}} {{invoice.custom.ordered}}",
            |_, _, _| {},
        );
        assert_eq!(r.text, "Novi Sad PO-88231 2026-12-30");
        // A date field reads as a date.
        let r = render("{{invoice.custom.ordered | date:\"D MMM\"}}", |_, _, _| {});
        assert_eq!(r.text, "30 Dec");
    }

    #[test]
    fn the_client_format_and_language_win_over_the_vault() {
        let r = render("{{period.start}} {{period.month}}", |_, _, c| {
            c.date_format = Some("D. MMMM YYYY".into());
            c.language = Some("sr".into());
        });
        assert_eq!(r.text, "1. decembar 2026 decembar 2026");
        let r = render("{{period.start}}", |s, _, _| {
            s.date_format = None;
        });
        assert_eq!(r.text, "2026-12-01");
    }

    #[test]
    fn without_an_invoice_its_placeholders_are_gaps_not_typos() {
        let (s, i, c, _) = records();
        let facts = Facts {
            settings: &s,
            identity: Some(("acme-studio", &i)),
            client: Some(("example-ltd", &c)),
            invoice: None,
            period: None,
            vault_dir: None,
        };
        let r = facts
            .context(Use::Text)
            .render("{{invoice.number}}{{period.start}}{{seq}}");
        assert_eq!(r.text, "");
        assert!(r.warnings.iter().all(|w| w.kind == WarningKind::Missing));
        assert_eq!(r.warnings.len(), 3);
    }
}

mod file_paths {
    use super::super::*;

    fn path_ctx(name: &str) -> Context {
        let mut c = Context::new(Use::FilePath);
        c.set("vault", Value::Text("/Users/me/My Drive/Invoices".into()));
        c.set("client.name", Value::Text(name.into()));
        c
    }

    // scenario: PH-05
    #[test]
    fn a_value_cannot_add_folders() {
        let r = path_ctx("A/B Studio").render("{{vault}}/output/{{client.name}}.pdf");
        assert_eq!(r.text, "/Users/me/My Drive/Invoices/output/A-B Studio.pdf");
        assert!(r.warnings.is_empty());
        let r = path_ctx(r"C:\x:y").render("out/{{client.name}}");
        assert_eq!(r.text, "out/C--x-y");
    }

    #[test]
    fn a_value_cannot_climb_up_or_hide_a_file() {
        assert_eq!(
            path_ctx("..").render("out/{{client.name}}/x").text,
            "out/--/x"
        );
        assert_eq!(
            path_ctx("../../etc").render("out/{{client.name}}").text,
            "out/---..-etc"
        );
        assert_eq!(
            path_ctx(".hidden").render("out/{{client.name}}").text,
            "out/-hidden"
        );
        assert_eq!(
            path_ctx("a<b>c|d?e*f\"g\u{0}h")
                .render("{{client.name}}")
                .text,
            "a-b-c-d-e-f-g-h"
        );
    }

    #[test]
    fn the_vault_folder_is_only_for_file_paths() {
        let mut c = Context::new(Use::Text);
        c.set("vault", Value::Text("/Users/me/Invoices".into()));
        let r = c.render("Saved in {{vault}}");
        assert_eq!(r.text, "Saved in ");
        assert_eq!(r.warnings[0].kind, WarningKind::OnlyInFilePaths);
    }
}

#[test]
fn the_catalog_matches_the_docs_table() {
    let doc = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/vault-format/custom-fields.md"),
    )
    .unwrap();
    let table = &doc[doc.find("| Placeholder |").unwrap()..];
    let table = &table[..table.find("\n\n").unwrap_or(table.len())];
    let mut documented: Vec<&str> = table
        .split("`{{")
        .skip(1)
        .filter_map(|s| s.split_once("}}`").map(|(p, _)| p))
        .filter(|p| !p.contains('<'))
        .collect();
    documented.sort();
    let mut catalog: Vec<&str> = CATALOG.iter().map(|(p, _)| *p).collect();
    catalog.sort();
    assert_eq!(documented, catalog);
}

mod review {
    use super::super::*;
    use super::{ctx, kinds};

    #[test]
    fn a_huge_padding_is_a_bad_filter_not_a_crash() {
        let r = ctx().render("{{seq | pad:70000}}");
        assert_eq!(r.text, "7");
        assert!(matches!(r.warnings[0].kind, WarningKind::BadFilter { .. }));
    }

    #[test]
    fn backslashes_in_file_paths_are_folder_separators() {
        let mut c = Context::new(Use::FilePath);
        c.set("vault", Value::Text(r"C:\V".into()));
        c.set("client.name", Value::Text("Ex".into()));
        assert_eq!(
            c.render(r"{{vault}}\out\{{client.name}}.pdf").text,
            r"C:\V\out\Ex.pdf"
        );
    }

    #[test]
    fn a_gap_in_a_file_path_never_makes_it_absolute_or_empty() {
        let c = Context::new(Use::FilePath);
        let r = c.render("{{client.slug}}/out/{{client.name}}/x.pdf");
        assert_eq!(r.text, "-/out/-/x.pdf");
        assert_eq!(r.warnings.len(), 2);
    }

    #[test]
    fn the_month_name_warns_for_a_language_without_names() {
        let mut c = ctx();
        c.dates("YYYY", "de");
        c.set(
            "period.month",
            Value::Month(chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap()),
        );
        let r = c.render("{{period.month}}");
        assert_eq!(r.text, "September 2026");
        assert_eq!(
            kinds(&r),
            vec![(
                "period.month".into(),
                WarningKind::Language {
                    language: "de".into()
                }
            )]
        );
    }

    #[test]
    fn an_unclosed_placeholder_before_another_keeps_both() {
        let r = ctx().render("Hi {{ client.name and {{seq}} end");
        assert_eq!(r.text, "Hi {{ client.name and 7 end");
        assert_eq!(
            kinds(&r),
            vec![("client.name and".into(), WarningKind::Unclosed)]
        );
    }

    #[test]
    fn serbian_with_a_script_tag_groups_amounts_the_serbian_way() {
        let mut c = ctx();
        c.dates("YYYY", "sr-Latn");
        c.set("total", Value::Money(123_450, "EUR".into()));
        assert_eq!(c.render("{{total}}").text, "1.234,50 EUR");
    }

    #[test]
    fn a_default_does_not_hide_a_misspelt_placeholder() {
        let r = ctx().render(r#"{{clinet.name | default:"x"}}"#);
        assert_eq!(r.text, "x");
        assert_eq!(
            kinds(&r),
            vec![("clinet.name".into(), WarningKind::Unknown)]
        );
    }
}
