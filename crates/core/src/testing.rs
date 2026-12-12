//! Test helpers shared with other crates' tests (feature `test-support`): a copy of the sample vault.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use crate::vault::{FileVault, Vault};

pub const SENT: &str = "invoices/acme-studio/2026/as-37-2026.toml";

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

pub fn sample() -> (tempfile::TempDir, Vault) {
    let dir = tempfile::tempdir().unwrap();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/vaults/v4-sample"),
        dir.path(),
    );
    // AS-37/2026 gets the series facts a sent invoice has, so the next number is AS-38/2026.
    let sent = dir.path().join(SENT);
    let text = fs::read_to_string(&sent).unwrap()
        + "\n[numbering]\nprefix = \"AS\"\nyear = 2026\nseq = 37\npattern = \"{{prefix}}-{{seq}}/{{year}}\"\n";
    fs::write(&sent, text).unwrap(); // allow-direct-write
    let vault = Vault::new(FileVault::open(dir.path()).unwrap());
    (dir, vault)
}

pub fn day(s: &str) -> chrono::NaiveDate {
    crate::invoices::compute::date(s).unwrap()
}
