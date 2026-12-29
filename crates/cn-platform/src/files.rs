use cn_core::{DirectorySnapshot, FileEntry};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Make a filename safe to pass as a positional command argument even when its
/// original spelling starts with '-'. No canonicalization: symlink paths remain
/// intact and missing targets produce the real operation's error.
pub fn absolute_path(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        Ok(path.to_path_buf())
    } else {
        std::env::current_dir()
            .map(|current| current.join(path))
            .map_err(|error| format!("Cannot determine current directory: {error}"))
    }
}

pub fn scan_directory(path: &Path, max_entries: usize) -> Result<DirectorySnapshot, String> {
    scan_directory_cancellable(path, max_entries, &AtomicBool::new(false))
}

/// Read only one directory. Enumeration and metadata happen off the UI thread.
///
/// Cancellation is checked between entries; it cannot interrupt a kernel call
/// already blocked on a slow network mount. The limit bounds enumeration and
/// memory. If reached, the caller must visibly mark the listing as partial.
pub fn scan_directory_cancellable(
    path: &Path,
    max_entries: usize,
    cancelled: &AtomicBool,
) -> Result<DirectorySnapshot, String> {
    if cancelled.load(Ordering::Relaxed) {
        return Err("Directory request cancelled".to_string());
    }
    let iterator =
        fs::read_dir(path).map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let mut entries = Vec::new();
    let mut skipped = 0;
    let mut truncated = false;
    for (seen, item) in iterator.enumerate() {
        if cancelled.load(Ordering::Relaxed) {
            return Err("Directory request cancelled".to_string());
        }
        if seen >= max_entries {
            truncated = true;
            break;
        }
        let entry = match item {
            Ok(entry) => entry,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        let entry_path = entry.path();
        // fs::metadata follows symlinks, unlike DirEntry::metadata on Unix.
        // Broken symlinks still appear as symlinks with no size.
        let metadata = if kind.is_dir() {
            None
        } else {
            fs::metadata(&entry_path).ok()
        };
        let is_dir = kind.is_dir() || metadata.as_ref().is_some_and(|meta| meta.is_dir());
        let bytes = metadata
            .filter(|meta| meta.is_file())
            .map(|meta| meta.len());
        entries.push(FileEntry {
            path: entry_path,
            name: entry.file_name().to_string_lossy().into_owned(),
            is_dir,
            is_symlink: kind.is_symlink(),
            bytes,
        });
    }
    if cancelled.load(Ordering::Relaxed) {
        return Err("Directory request cancelled".to_string());
    }
    // Cache the lowercase key once per entry instead of allocating on every
    // comparison. PathBuf is the deterministic tie-break for lossy display names.
    entries
        .sort_by_cached_key(|entry| (!entry.is_dir, entry.name.to_lowercase(), entry.path.clone()));
    Ok(DirectorySnapshot {
        path: path.to_path_buf(),
        entries,
        truncated,
        skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicU64;

    static NEXT_TEST: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_TEST.fetch_add(1, Ordering::Relaxed);
            let path =
                std::env::temp_dir().join(format!("cn-platform-{}-{id}", std::process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn scanner_orders_directories_first_and_reports_real_file_sizes() {
        let dir = TestDirectory::new();
        fs::write(dir.0.join("alpha.txt"), b"hello").unwrap();
        fs::write(dir.0.join("Beta.txt"), b"world!").unwrap();
        fs::create_dir(dir.0.join("z-folder")).unwrap();
        let snapshot = scan_directory(&dir.0, 100).unwrap();
        assert_eq!(snapshot.entries.len(), 3);
        assert_eq!(snapshot.entries[0].name, "z-folder");
        assert!(snapshot.entries[0].is_dir);
        assert_eq!(snapshot.entries[0].bytes, None);
        assert_eq!(snapshot.entries[1].name, "alpha.txt");
        assert_eq!(snapshot.entries[1].bytes, Some(5));
        assert_eq!(snapshot.entries[2].bytes, Some(6));
        assert!(!snapshot.truncated);
        assert_eq!(snapshot.skipped, 0);
    }

    #[test]
    fn enumeration_cap_is_visible_and_zero_limit_does_not_load_entries() {
        let dir = TestDirectory::new();
        fs::write(dir.0.join("one"), []).unwrap();
        fs::write(dir.0.join("two"), []).unwrap();
        let one = scan_directory(&dir.0, 1).unwrap();
        assert_eq!(one.entries.len(), 1);
        assert!(one.truncated);
        let zero = scan_directory(&dir.0, 0).unwrap();
        assert!(zero.entries.is_empty());
        assert!(zero.truncated);
        assert!(!scan_directory(&dir.0, 2).unwrap().truncated);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_and_non_utf8_paths_are_preserved() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;
        use std::os::unix::fs::symlink;

        let dir = TestDirectory::new();
        let folder = dir.0.join("folder");
        fs::create_dir(&folder).unwrap();
        symlink(&folder, dir.0.join("folder-link")).unwrap();
        symlink(dir.0.join("missing"), dir.0.join("broken-link")).unwrap();
        let unusual_path = dir.0.join(OsString::from_vec(vec![b'f', 0xff]));
        fs::write(&unusual_path, b"data").unwrap();
        let snapshot = scan_directory(&dir.0, 20).unwrap();
        let link = snapshot
            .entries
            .iter()
            .find(|entry| entry.name == "folder-link")
            .unwrap();
        assert!(link.is_dir && link.is_symlink);
        let broken = snapshot
            .entries
            .iter()
            .find(|entry| entry.name == "broken-link")
            .unwrap();
        assert!(broken.is_symlink);
        assert!(!broken.is_dir);
        assert_eq!(broken.bytes, None);
        assert!(
            snapshot
                .entries
                .iter()
                .any(|entry| entry.path == unusual_path)
        );
    }

    #[test]
    fn cancellation_and_missing_directory_are_errors() {
        let dir = TestDirectory::new();
        assert!(scan_directory_cancellable(&dir.0, 100, &AtomicBool::new(true)).is_err());
        assert!(scan_directory(&dir.0.join("absent"), 100).is_err());
    }

    #[test]
    fn dash_prefixed_filename_becomes_an_absolute_argument() {
        let absolute = absolute_path(Path::new("--help")).unwrap();
        assert!(absolute.is_absolute());
        assert_eq!(absolute.file_name().unwrap(), "--help");
    }
}
