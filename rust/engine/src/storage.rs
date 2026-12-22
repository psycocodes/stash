//! Disk checks: free space before a download, and cleanup of leftovers that are provably ours.

use std::path::Path;

/// Free bytes available to this process on the filesystem holding `path` (or its nearest existing
/// parent). `None` when it cannot be determined; callers then proceed.
pub fn free_space(path: &Path) -> Option<u64> {
    #[cfg(unix)]
    #[allow(clippy::useless_conversion)] // the statvfs fields are u32 on 32-bit Android
    {
        use std::os::unix::ffi::OsStrExt;
        let existing = path.ancestors().find(|p| p.exists())?;
        let c = std::ffi::CString::new(existing.as_os_str().as_bytes()).ok()?;
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: `c` is a valid NUL-terminated path and `s` a writable statvfs.
        (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then(|| u64::from(s.f_bavail).saturating_mul(u64::from(s.f_frsize)))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

/// Fail early, with a readable message, when `need` bytes (plus a safety margin) will not fit at
/// `dir`. `need == 0` and an unreadable free-space figure both pass.
pub fn preflight(dir: &Path, need: u64) -> Result<(), String> {
    if need == 0 {
        return Ok(());
    }
    // 5 % for filesystem overhead and size estimates that run low, and at least 32 MiB of headroom.
    let wanted = need.saturating_add((need / 20).max(32 << 20));
    match free_space(dir) {
        Some(free) if free < wanted => Err(format!("Not enough free storage: this needs about {} but only {} is free", human(wanted), human(free))),
        _ => Ok(()),
    }
}

fn human(b: u64) -> String {
    const U: [&str; 4] = ["B", "KB", "MB", "GB"];
    let (mut v, mut i) = (b as f64, 0);
    while v >= 1000.0 && i < U.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    if i == 0 { format!("{b} B") } else { format!("{v:.1} {}", U[i]) }
}

/// Disk space taken by the regular files under `dir` (0 when it does not exist). A download in ranged
/// parts gives its file the full length at once; only what was written counts.
pub fn dir_size(dir: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            #[cfg(unix)]
            Ok(m) => m.len().min(std::os::unix::fs::MetadataExt::blocks(&m) * 512),
            #[cfg(not(unix))]
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// Remove `<data>/work/<id>` folders whose job no longer needs them: the job is gone, finished or
/// cancelled. Only folders named by a plain job number are touched, and only inside our work folder.
/// Returns how many were removed.
pub fn sweep_work(work: &Path, keep: impl Fn(u64) -> bool) -> usize {
    let Ok(rd) = std::fs::read_dir(work) else { return 0 };
    rd.flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| e.file_name().to_str().and_then(|n| n.parse::<u64>().ok().filter(|id| id.to_string() == n)).is_some_and(|id| !keep(id)))
        .filter(|e| std::fs::remove_dir_all(e.path()).is_ok())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("dl-storage-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn preflight_passes_unknown_and_small_fails_huge() {
        let d = tmp("pre");
        assert!(preflight(&d, 0).is_ok());
        assert!(preflight(&d, 1000).is_ok());
        assert!(preflight(&d.join("not/yet/created"), 1000).is_ok(), "a missing folder is measured at its parent");
        let e = preflight(&d, u64::MAX / 4).unwrap_err();
        assert!(e.starts_with("Not enough free storage"), "{e}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn dir_size_leaves_out_what_a_partial_file_has_not_written() {
        let d = tmp("sparse");
        let f = std::fs::File::create(d.join("video.mp4")).unwrap();
        f.set_len(1 << 30).unwrap();
        std::os::unix::fs::FileExt::write_all_at(&f, &[1; 1 << 20], 0).unwrap();
        f.sync_all().unwrap(); // blocks are given out when data reaches the disk
        let n = dir_size(&d);
        assert!((1 << 20..1 << 24).contains(&n), "{n}");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human(999), "999 B");
        assert_eq!(human(1_500_000), "1.5 MB");
    }

    #[test]
    fn sweep_removes_only_numbered_orphans() {
        let w = tmp("sweep");
        for n in ["1", "2", "3", "07", "notes", "4x"] {
            std::fs::create_dir_all(w.join(n)).unwrap();
            std::fs::write(w.join(n).join("video.mp4"), b"x").unwrap();
        }
        std::fs::write(w.join("5"), b"a file named like a job is not ours").unwrap();
        assert_eq!(sweep_work(&w, |id| id == 2), 2, "1 and 3 go");
        for kept in ["2", "07", "notes", "4x"] {
            assert!(w.join(kept).exists(), "{kept}");
        }
        assert!(w.join("5").is_file() && !w.join("1").exists() && !w.join("3").exists());
        assert_eq!(dir_size(&w.join("2")), 1);
        std::fs::remove_dir_all(w).unwrap();
    }
}
