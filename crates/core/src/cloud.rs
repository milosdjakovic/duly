//! Files a cloud folder keeps only online. With "Optimise Mac Storage", iCloud Drive leaves a
//! placeholder on disk and reading it fails with `EDEADLK` ("Resource deadlock avoided") until the
//! file is downloaded. Reads ask iCloud for the file and wait for it.

use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

/// How long a read waits for iCloud to download a file.
pub const WAIT: Duration = Duration::from_secs(15);

/// `EDEADLK` on macOS: what reading a file iCloud hasn't downloaded returns.
const OFFLINE: i32 = 11;

/// Whether `err` means the file is in iCloud but not on this Mac yet.
pub fn is_offline(err: &io::Error) -> bool {
    cfg!(target_os = "macos") && err.raw_os_error() == Some(OFFLINE)
}

/// Runs `read`; when the file is only in iCloud, asks for it and tries again until it has
/// arrived or `wait` has passed (then the offline error is returned).
pub fn read_with<T>(
    path: &Path,
    wait: Duration,
    mut read: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    let first = read();
    match first {
        Err(e) if is_offline(&e) => {
            start_download(path);
            let end = Instant::now() + wait;
            loop {
                std::thread::sleep(Duration::from_millis(200));
                match read() {
                    Err(e) if is_offline(&e) && Instant::now() < end => continue,
                    other => return other,
                }
            }
        }
        other => other,
    }
}

#[cfg(target_os = "macos")]
fn start_download(path: &Path) {
    use objc2_foundation::{NSFileManager, NSString, NSURL};
    let Some(text) = path.to_str() else { return };
    let url = NSURL::fileURLWithPath(&NSString::from_str(text));
    // Errors (not an iCloud file, no network) show up as the read still failing.
    let _ = NSFileManager::defaultManager().startDownloadingUbiquitousItemAtURL_error(&url);
}

#[cfg(not(target_os = "macos"))]
fn start_download(_path: &Path) {}

#[cfg(test)]
mod tests;
