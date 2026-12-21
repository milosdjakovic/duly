//! Format 8 → 9: an email account can be signed in with Google or Microsoft (#6): `provider`
//! (`google` or `microsoft`) and `client_id` (text), both new and optional; a v8 account reads as
//! it did, sending over SMTP. A v8 account could hold one of them already, typed by hand: kept when
//! it is text, as v9 reads it, and moved to `<key>_v8` when it isn't, so the file still reads and
//! nothing is lost.

use toml_edit::{DocumentMut, TableLike};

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
    for key in ["provider", "client_id"] {
        if account.get(key).is_some_and(|v| v.as_str().is_none())
            && let Some(item) = account.remove(key)
        {
            account.insert(&format!("{key}_v8"), item);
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
    fn hand_written_sign_in_keys_of_another_type_are_kept_under_another_name() {
        assert_eq!(
            run(
                "vault",
                "[[email_accounts]]\nid = \"a\"\nprovider = 1\nclient_id = true\n"
            ),
            "[[email_accounts]]\nid = \"a\"\nprovider_v8 = 1\nclient_id_v8 = true\n"
        );
        let text = "[[email_accounts]]\nid = \"a\"\nprovider = \"google\"\nclient_id = \"x\"\n";
        assert_eq!(run("vault", text), text);
        assert_eq!(run("client", "provider = 3\n"), "provider = 3\n");
    }
}
