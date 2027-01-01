//! Deletion safety: user-file deletion is only ever allowed inside a small
//! allow-list of roots, verified after canonicalisation so symlinks and
//! ".." can never escape.

use std::path::{Path, PathBuf};

use crate::util;

/// Roots inside which the app may delete user files.
pub fn allowed_delete_roots() -> Vec<PathBuf> {
    vec![
        util::cache_dir(),
        util::trash_dir(),
        util::home_dir().join(".local/share/Trash"),
    ]
}

/// Canonicalise `path` and check it sits strictly inside one allowed root.
/// Returns the canonical path on success.
pub fn validate_deletable(path: &Path) -> Result<PathBuf, String> {
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("cannot resolve {}: {}", path.display(), e))?;
    for root in allowed_delete_roots() {
        if let Ok(root_canonical) = root.canonicalize() {
            if canonical != root_canonical && canonical.starts_with(&root_canonical) {
                return Ok(canonical);
            }
        }
    }
    Err(format!(
        "refusing to delete outside allowed roots: {}",
        path.display()
    ))
}

/// Delete a file or directory after validation. Returns freed bytes.
pub fn delete_user_path(path: &Path) -> Result<u64, String> {
    let canonical = validate_deletable(path)?;
    let meta = std::fs::symlink_metadata(&canonical)
        .map_err(|e| format!("{}: {}", canonical.display(), e))?;
    let freed = if meta.is_dir() {
        util::dir_size(&canonical).0
    } else {
        meta.len()
    };
    if meta.is_dir() {
        std::fs::remove_dir_all(&canonical)
            .map_err(|e| format!("{}: {}", canonical.display(), e))?;
    } else {
        std::fs::remove_file(&canonical).map_err(|e| format!("{}: {}", canonical.display(), e))?;
    }
    Ok(freed)
}

/// Empty a directory's contents (the directory itself stays). The directory
/// must itself be an allowed root or inside one.
pub fn empty_directory(dir: &Path) -> Result<u64, String> {
    let canonical = dir
        .canonicalize()
        .map_err(|e| format!("cannot resolve {}: {}", dir.display(), e))?;
    let is_root = allowed_delete_roots().iter().any(|r| {
        r.canonicalize()
            .map(|rc| rc == canonical || canonical.starts_with(&rc))
            .unwrap_or(false)
    });
    if !is_root {
        return Err(format!(
            "refusing to empty outside allowed roots: {}",
            dir.display()
        ));
    }
    let mut freed = 0u64;
    if let Ok(entries) = std::fs::read_dir(&canonical) {
        for entry in entries.flatten() {
            let p = entry.path();
            // Each child is re-validated individually before deletion.
            if let Ok(bytes) = delete_user_path(&p) {
                freed = freed.saturating_add(bytes);
            }
        }
    }
    Ok(freed)
}

/// Move a file to the freedesktop trash (~/.local/share/Trash) with a
/// .trashinfo record, so the user can restore it from their file manager.
/// Only paths inside the home directory may be trashed through the app.
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("cannot resolve {}: {}", path.display(), e))?;
    let home = util::home_dir();
    let home_canonical = home
        .canonicalize()
        .map_err(|e| format!("cannot resolve home: {}", e))?;
    if canonical == home_canonical || !canonical.starts_with(&home_canonical) {
        return Err(format!(
            "refusing to trash outside home: {}",
            path.display()
        ));
    }
    let trash = util::trash_dir();
    let files_dir = trash.join("files");
    let info_dir = trash.join("info");
    std::fs::create_dir_all(&files_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&info_dir).map_err(|e| e.to_string())?;

    let base = canonical
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let mut dest_name = base.clone();
    let mut counter = 1;
    while files_dir.join(&dest_name).exists()
        || info_dir.join(format!("{}.trashinfo", dest_name)).exists()
    {
        counter += 1;
        dest_name = format!("{} ({})", base, counter);
    }
    let dest = files_dir.join(&dest_name);
    // Write the info file first, like real trash implementations.
    let info = format!(
        "[Trash Info]\nPath={}\nDeletionDate={}\n",
        canonical.display(),
        iso_now()
    );
    std::fs::write(info_dir.join(format!("{}.trashinfo", dest_name)), info)
        .map_err(|e| e.to_string())?;
    match std::fs::rename(&canonical, &dest) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Cross-filesystem: copy then remove.
            if canonical.is_dir() {
                copy_dir(&canonical, &dest)?;
                std::fs::remove_dir_all(&canonical).map_err(|e| e.to_string())?;
            } else {
                std::fs::copy(&canonical, &dest).map_err(|e| e.to_string())?;
                std::fs::remove_file(&canonical).map_err(|e| e.to_string())?;
            }
            Ok(())
        }
    }
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
        let ft = entry.file_type().map_err(|e| e.to_string())?;
        let target = dst.join(entry.file_name());
        if ft.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if ft.is_file() {
            std::fs::copy(entry.path(), &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn iso_now() -> String {
    // Local time is not available without crates; UTC is acceptable for
    // .trashinfo (file managers tolerate it).
    let ts = util::now_epoch();
    let days = ts.div_euclid(86400);
    let secs = ts.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        y,
        m,
        d,
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Tests mutate ARCH_SWEEP_HOME; serialise them.
    static LOCK: Mutex<()> = Mutex::new(());

    fn fake_home(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("arch-sweep-test-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".cache/app")).unwrap();
        std::fs::create_dir_all(dir.join("Documents")).unwrap();
        std::fs::write(dir.join(".cache/app/data.bin"), vec![0u8; 100]).unwrap();
        std::fs::write(dir.join("Documents/keep.txt"), b"keep").unwrap();
        std::env::set_var("ARCH_SWEEP_HOME", &dir);
        dir
    }

    #[test]
    fn deletion_restricted_to_cache_and_trash() {
        let _guard = LOCK.lock().unwrap();
        let home = fake_home("safety");
        // Inside cache: allowed.
        assert!(validate_deletable(&home.join(".cache/app/data.bin")).is_ok());
        assert!(validate_deletable(&home.join(".cache/app")).is_ok());
        // The cache root itself: not deletable as a path.
        assert!(validate_deletable(&home.join(".cache")).is_err());
        // Documents: refused.
        assert!(validate_deletable(&home.join("Documents/keep.txt")).is_err());
        assert!(delete_user_path(&home.join("Documents/keep.txt")).is_err());
        assert!(home.join("Documents/keep.txt").exists());
        // Escaping via .. : refused after canonicalisation.
        assert!(validate_deletable(&home.join(".cache/../Documents/keep.txt")).is_err());
        // Outside home entirely: refused.
        assert!(validate_deletable(Path::new("/etc/hostname")).is_err());
        // Symlink inside cache pointing outside: refused.
        #[cfg(unix)]
        {
            let link = home.join(".cache/escape");
            let _ = std::os::unix::fs::symlink(home.join("Documents/keep.txt"), &link);
            assert!(validate_deletable(&link).is_err());
        }
        let freed = delete_user_path(&home.join(".cache/app")).unwrap();
        assert_eq!(freed, 100);
        assert!(!home.join(".cache/app").exists());
    }

    #[test]
    fn trash_move_creates_info() {
        let _guard = LOCK.lock().unwrap();
        let home = fake_home("trash");
        let target = home.join("Documents/keep.txt");
        move_to_trash(&target).unwrap();
        assert!(!target.exists());
        assert!(home.join(".local/share/Trash/files/keep.txt").exists());
        let info = std::fs::read_to_string(home.join(".local/share/Trash/info/keep.txt.trashinfo"))
            .unwrap();
        assert!(info.contains("[Trash Info]"));
        // Outside home refused.
        assert!(move_to_trash(Path::new("/etc/hostname")).is_err());
    }
}
