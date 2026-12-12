use super::*;
use std::cell::Cell;

fn offline() -> io::Error {
    io::Error::from_raw_os_error(OFFLINE)
}

#[test]
fn a_file_only_in_icloud_is_recognised() {
    assert!(is_offline(&offline()));
    assert!(!is_offline(&io::Error::from(io::ErrorKind::NotFound)));
}

// scenario: VAULT-19
#[test]
fn a_file_only_in_icloud_is_read_once_it_has_downloaded() {
    let tries = Cell::new(0);
    let got = read_with(
        Path::new("/nowhere/logo.svg"),
        Duration::from_secs(2),
        || {
            tries.set(tries.get() + 1);
            if tries.get() < 3 {
                Err(offline())
            } else {
                Ok("svg")
            }
        },
    );
    assert_eq!(got.unwrap(), "svg");
    assert_eq!(tries.get(), 3);
}

#[test]
fn a_download_that_takes_too_long_gives_up_with_the_offline_error() {
    let started = Instant::now();
    let got: io::Result<()> = read_with(
        Path::new("/nowhere/logo.svg"),
        Duration::from_millis(600),
        || Err(offline()),
    );
    assert!(is_offline(&got.unwrap_err()));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn other_errors_are_returned_at_once() {
    let tries = Cell::new(0);
    let got: io::Result<()> = read_with(Path::new("/x"), Duration::from_secs(5), || {
        tries.set(tries.get() + 1);
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    });
    assert_eq!(got.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(tries.get(), 1);
}

// scenario: VAULT-19
#[test]
fn the_error_says_what_to_do() {
    let e = crate::vault::VaultError::io("logo.svg", offline());
    assert!(e.to_string().contains("iCloud"), "{e}");
    assert!(e.to_string().contains("Finder"), "{e}");
}
