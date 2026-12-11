use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::{Entry, EntryKind, Result, VaultError, VaultPath, VaultStore};

/// Suffix of temporary files written before the atomic rename.
const TMP_SUFFIX: &str = ".tmp";

/// A vault stored as a folder on disk (local, iCloud, Google Drive…).
#[derive(Debug, Clone)]
pub struct FileVault {
    root: PathBuf,
}

impl FileVault {
    /// Opens an existing folder as a vault.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        if !root.is_dir() {
            return Err(VaultError::NotAFolder {
                path: root.display().to_string(),
            });
        }
        Ok(Self { root })
    }

    /// Opens a folder as a vault, creating it (and its parents) if it doesn't exist.
    pub fn create(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(|e| VaultError::io(root.display(), e))?;
        Self::open(root)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn full(&self, path: &VaultPath) -> PathBuf {
        let mut full = self.root.clone();
        full.extend(path.segments());
        full
    }
}

impl VaultStore for FileVault {
    fn read(&self, path: &VaultPath) -> Result<Option<String>> {
        let full = self.full(path);
        // A vault in iCloud Drive: a file not downloaded yet is fetched first.
        match crate::cloud::read_with(&full, crate::cloud::WAIT, || fs::read_to_string(&full)) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(VaultError::io(path, e)),
        }
    }

    fn read_bytes(&self, path: &VaultPath) -> Result<Option<Vec<u8>>> {
        let full = self.full(path);
        match crate::cloud::read_with(&full, crate::cloud::WAIT, || fs::read(&full)) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(VaultError::io(path, e)),
        }
    }

    fn write(&self, path: &VaultPath, text: &str) -> Result<()> {
        self.write_bytes(path, text.as_bytes())
    }

    fn write_bytes(&self, path: &VaultPath, bytes: &[u8]) -> Result<()> {
        if path.is_root() {
            return Err(VaultError::InvalidPath {
                path: String::new(),
            });
        }
        atomic_write(&self.full(path), bytes).map_err(|e| VaultError::io(path, e))
    }

    fn exists(&self, path: &VaultPath) -> bool {
        self.full(path).exists()
    }

    fn list(&self, dir: &VaultPath) -> Result<Vec<Entry>> {
        let entries = match fs::read_dir(self.full(dir)) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(VaultError::io(dir, e)),
        };
        let mut out = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| VaultError::io(dir, e))?;
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue; // not valid UTF-8: not something Duly wrote
            };
            if name.starts_with('.') || name.ends_with(TMP_SUFFIX) {
                continue;
            }
            let Ok(path) = dir.join(&name) else { continue };
            let kind = match entry.file_type() {
                Ok(t) if t.is_dir() => EntryKind::Folder,
                Ok(_) => EntryKind::File,
                Err(e) => return Err(VaultError::io(&path, e)),
            };
            out.push(Entry { path, kind });
        }
        out.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(out)
    }

    fn trash(&self, path: &VaultPath) -> Result<()> {
        let from = self.full(path);
        if !from.exists() {
            return Err(VaultError::NotFound {
                path: path.to_string(),
            });
        }
        let stamp = chrono::Local::now()
            .format("%Y-%m-%d_%H-%M-%S%.3f")
            .to_string();
        let trash = self.root.join(".duly").join("trash");
        // Never overwrite an earlier trashed copy, even within the same millisecond.
        let mut folder = trash.join(&stamp);
        let mut n = 1;
        while folder.join(path.as_str()).exists() {
            folder = trash.join(format!("{stamp}-{n}"));
            n += 1;
        }
        let mut to = folder;
        to.extend(path.segments());
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| VaultError::io(path, e))?;
        }
        fs::rename(&from, &to).map_err(|e| VaultError::io(path, e))?;
        crate::history::removed(&from);
        Ok(())
    }
}

/// Writes `bytes` to `target` so that a crash at any moment leaves either the old file or the new
/// one: write a temp file next to it, flush it to disk, rename it over the target.
pub(crate) fn atomic_write(target: &Path, bytes: &[u8]) -> io::Result<()> {
    atomic_write_with(target, bytes, || Ok(()))?;
    crate::history::wrote(target, bytes);
    Ok(())
}

/// Renames `path` to `<name>.broken-<stamp>` (or `…-<n>` if that exists) in the same folder,
/// so an unreadable file stays available to the user. Returns the new path.
pub(crate) fn keep_aside(path: &Path, stamp: &str) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?
        .to_string_lossy()
        .into_owned();
    let mut to = path.with_file_name(format!("{name}.broken-{stamp}"));
    let mut n = 1;
    while to.exists() {
        to = path.with_file_name(format!("{name}.broken-{stamp}-{n}"));
        n += 1;
    }
    rename_with_retry(path, &to)?;
    Ok(to)
}

/// [`atomic_write`] with a hook that runs after the temp file is complete and before the rename.
/// Tests use it to simulate a failure at the worst moment.
fn atomic_write_with(
    target: &Path,
    bytes: &[u8],
    before_rename: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    // Write through a symlink to the file it points to, so the link stays a link.
    let target = match fs::symlink_metadata(target) {
        Ok(m) if m.file_type().is_symlink() => fs::canonicalize(target)?,
        _ => target.to_path_buf(),
    };
    let dir = target
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no folder"))?;
    fs::create_dir_all(dir)?;
    let tmp = dir.join(tmp_name(&target));
    let permissions = fs::metadata(&target).ok().map(|m| m.permissions());

    let result = (|| {
        // create_new: never write into another writer's temp file.
        let mut file = File::options().write(true).create_new(true).open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        if let Some(permissions) = permissions {
            fs::set_permissions(&tmp, permissions)?;
        }
        before_rename()?;
        rename_with_retry(&tmp, &target)?;
        sync_dir(dir);
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// `<name>.<pid>-<n>.tmp`: unique per write, still ignored by `list` because of the suffix.
fn tmp_name(target: &Path) -> std::ffi::OsString {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}-{n}{TMP_SUFFIX}", std::process::id()));
    name
}

/// On Windows a sync client or antivirus briefly holding the file makes the rename fail with
/// "access denied". Retry a few times before giving up; the old file stays intact either way.
fn rename_with_retry(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 0;
    loop {
        match fs::rename(from, to) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && attempt < 5 => {
                attempt += 1;
                std::thread::sleep(std::time::Duration::from_millis(50 * attempt));
            }
            other => return other,
        }
    }
}

/// Makes the rename itself durable. Best effort: not all platforms or file systems support it.
fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(d) = File::open(dir) {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vault() -> (tempfile::TempDir, FileVault) {
        let dir = tempfile::tempdir().unwrap();
        let v = FileVault::open(dir.path()).unwrap();
        (dir, v)
    }

    fn p(s: &str) -> VaultPath {
        VaultPath::new(s).unwrap()
    }

    #[test]
    fn open_requires_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        assert!(FileVault::open(dir.path().join("missing")).is_err());
    }

    #[test]
    fn images_are_written_byte_for_byte() {
        let (d, v) = vault();
        let png = [0x89, b'P', b'N', b'G', 0, 0xff];
        assert!(!v.exists(&p("identities/acme/logo.png")));
        v.write_bytes(&p("identities/acme/logo.png"), &png).unwrap();
        assert!(v.exists(&p("identities/acme/logo.png")));
        assert!(v.exists(&p("identities/acme")));
        assert_eq!(
            fs::read(d.path().join("identities/acme/logo.png")).unwrap(),
            png
        );
    }

    #[test]
    fn write_creates_folders_and_reads_back() {
        let (_d, v) = vault();
        v.write(&p("clients/acme.toml"), "name = \"Acme\"\n")
            .unwrap();
        assert_eq!(
            v.read(&p("clients/acme.toml")).unwrap().unwrap(),
            "name = \"Acme\"\n"
        );
        assert_eq!(v.read(&p("clients/none.toml")).unwrap(), None);
    }

    // scenario: VAULT-01
    #[test]
    fn failure_before_rename_leaves_old_file_intact() {
        let (d, _v) = vault();
        let target = d.path().join("vault.toml");
        fs::write(&target, "old").unwrap();
        let err =
            atomic_write_with(&target, b"new", || Err(io::Error::other("killed"))).unwrap_err();
        assert_eq!(err.to_string(), "killed");
        assert_eq!(fs::read_to_string(&target).unwrap(), "old");
        assert_eq!(
            fs::read_dir(d.path()).unwrap().count(),
            1,
            "temp file left behind"
        );
    }

    // scenario: VAULT-01
    #[test]
    fn leftover_temp_file_is_ignored_and_replaced() {
        // A crash after writing the temp file and before the rename leaves this behind.
        let (d, v) = vault();
        fs::write(d.path().join("vault.toml"), "old").unwrap();
        fs::write(d.path().join("vault.toml.tmp"), "half writ").unwrap();
        assert_eq!(v.read(&p("vault.toml")).unwrap().unwrap(), "old");
        let names: Vec<_> = v
            .list(&VaultPath::root())
            .unwrap()
            .into_iter()
            .map(|e| e.path)
            .collect();
        assert_eq!(names, vec![p("vault.toml")]);
        v.write(&p("vault.toml"), "new").unwrap();
        assert_eq!(v.read(&p("vault.toml")).unwrap().unwrap(), "new");
    }

    // scenario: VAULT-08
    #[test]
    fn trashing_twice_keeps_both_copies() {
        let (d, v) = vault();
        v.write(&p("a.toml"), "1").unwrap();
        v.trash(&p("a.toml")).unwrap();
        v.write(&p("a.toml"), "2").unwrap();
        v.trash(&p("a.toml")).unwrap();
        let mut copies: Vec<String> = fs::read_dir(d.path().join(".duly/trash"))
            .unwrap()
            .map(|e| fs::read_to_string(e.unwrap().path().join("a.toml")).unwrap())
            .collect();
        copies.sort();
        assert_eq!(copies, vec!["1", "2"]);
    }

    #[cfg(unix)]
    #[test]
    fn keeps_permissions_and_symlinks() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let (d, v) = vault();
        let real = d.path().join("real.toml");
        fs::write(&real, "old").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&real, d.path().join("vault.toml")).unwrap();
        v.write(&p("vault.toml"), "new").unwrap();
        assert!(
            fs::symlink_metadata(d.path().join("vault.toml"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_to_string(&real).unwrap(), "new");
        assert_eq!(
            fs::metadata(&real).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn list_skips_hidden_and_sorts() {
        let (d, v) = vault();
        fs::create_dir_all(d.path().join(".duly")).unwrap();
        fs::create_dir_all(d.path().join("clients")).unwrap();
        fs::write(d.path().join("vault.toml"), "").unwrap();
        fs::write(d.path().join(".DS_Store"), "").unwrap();
        let entries = v.list(&VaultPath::root()).unwrap();
        assert_eq!(
            entries,
            vec![
                Entry {
                    path: p("clients"),
                    kind: EntryKind::Folder
                },
                Entry {
                    path: p("vault.toml"),
                    kind: EntryKind::File
                },
            ]
        );
        assert!(v.list(&p("missing")).unwrap().is_empty());
    }

    // scenario: VAULT-08
    #[test]
    fn trash_moves_the_file() {
        let (d, v) = vault();
        v.write(&p("clients/acme.toml"), "x").unwrap();
        v.trash(&p("clients/acme.toml")).unwrap();
        assert_eq!(v.read(&p("clients/acme.toml")).unwrap(), None);
        let trash = d.path().join(".duly/trash");
        let stamp = fs::read_dir(&trash)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read_to_string(stamp.join("clients/acme.toml")).unwrap(),
            "x"
        );
        assert!(matches!(
            v.trash(&p("clients/acme.toml")),
            Err(VaultError::NotFound { .. })
        ));
    }

    #[test]
    fn root_cannot_be_written() {
        let (_d, v) = vault();
        assert!(v.write(&VaultPath::root(), "x").is_err());
    }
}
