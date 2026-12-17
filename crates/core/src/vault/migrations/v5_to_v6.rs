//! Format 5 → 6: an email account in vault.toml may save a copy of what it sends to its Sent
//! folder over IMAP: `save_to_sent` (true/false), `imap_host` (text), `imap_port` (a number) and
//! `sent_folder` (text), all new and optional; a v5 account reads as not saving copies. A v5
//! account could hold one of them already, typed by hand: kept when it has the type v6 reads, and
//! moved to `<key>_v5` when it hasn't, so the file still reads and nothing is lost.

use toml_edit::{DocumentMut, Item, TableLike};

pub fn migrate(kind: &str, doc: &mut DocumentMut) -> Result<(), String> {
    if kind != "vault" {
        return Ok(());
    }
    let Some(accounts) = doc.get_mut("email_accounts") else {
        return Ok(());
    };
    if let Some(list) = accounts.as_array_of_tables_mut() {
        for t in list.iter_mut() {
            fix(t);
        }
    } else if let Some(list) = accounts.as_array_mut() {
        for v in list.iter_mut() {
            if let Some(t) = v.as_inline_table_mut() {
                fix(t);
            }
        }
    }
    Ok(())
}

fn fix(account: &mut dyn TableLike) {
    let fits = |key: &str, item: &Item| match key {
        "save_to_sent" => item.as_bool().is_some(),
        "imap_port" => item
            .as_integer()
            .is_some_and(|p| (1..=i64::from(u16::MAX)).contains(&p)),
        _ => item.as_str().is_some(),
    };
    for key in ["save_to_sent", "imap_host", "imap_port", "sent_folder"] {
        if account.get(key).is_some_and(|v| !fits(key, v))
            && let Some(item) = account.remove(key)
        {
            account.insert(&format!("{key}_v5"), item);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(kind: &str, text: &str) -> String {
        let mut doc: DocumentMut = text.parse().unwrap();
        migrate(kind, &mut doc).unwrap();
        doc.to_string()
    }

    #[test]
    fn hand_written_imap_keys_of_another_type_are_kept_under_another_name() {
        assert_eq!(
            run(
                "vault",
                "[[email_accounts]]\nid = \"a\"\nsave_to_sent = \"yes\"\nimap_port = 99999\n"
            ),
            "[[email_accounts]]\nid = \"a\"\nsave_to_sent_v5 = \"yes\"\nimap_port_v5 = 99999\n"
        );
        // The types v6 reads stay; other kinds don't change.
        let text = "[[email_accounts]]\nid = \"a\"\nsave_to_sent = true\nimap_host = \"imap.x\"\nimap_port = 993\nsent_folder = \"Sent\"\n";
        assert_eq!(run("vault", text), text);
        assert_eq!(run("client", "save_to_sent = 3\n"), "save_to_sent = 3\n");
    }
}
