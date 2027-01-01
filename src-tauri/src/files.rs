//! Largest files and duplicate detection in the home directory.
//! Duplicates: group by size, then partial hash (head+tail), then full
//! SHA-256, hashing in parallel across threads.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::hash::Sha256;
use crate::model::{BigFile, DuplicateGroup, FilesScan};
use crate::util;

const MAX_FILES: u64 = 400_000;
const MIN_DUPLICATE_SIZE: u64 = 1024 * 1024; // 1 MiB

fn excluded(rel: &Path) -> bool {
    let s = rel.to_string_lossy();
    s.starts_with(".cache")
        || s.starts_with(".local/share/Trash")
        || s.starts_with(".local/share/flatpak")
        || s.starts_with(".var/app")
        || s.contains("/.git/")
        || s.starts_with(".rustup")
        || s.starts_with(".cargo/registry")
}

pub fn walk_home() -> (Vec<(PathBuf, u64, Option<i64>)>, bool) {
    let home = util::home_dir();
    let mut out: Vec<(PathBuf, u64, Option<i64>)> = Vec::new();
    let mut truncated = false;
    let mut stack: Vec<PathBuf> = vec![home.clone()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if let Ok(rel) = path.strip_prefix(&home) {
                if excluded(rel) {
                    continue;
                }
            }
            let ft = match entry.file_type() {
                Ok(f) => f,
                Err(_) => continue,
            };
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file() {
                if out.len() as u64 >= MAX_FILES {
                    truncated = true;
                    continue;
                }
                if let Ok(m) = entry.metadata() {
                    let modified = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64);
                    out.push((path, m.len(), modified));
                }
            }
        }
    }
    (out, truncated)
}

fn to_big_file(path: &Path, bytes: u64, modified: Option<i64>) -> BigFile {
    BigFile {
        path: path.to_string_lossy().to_string(),
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        bytes,
        modified,
    }
}

pub fn scan_files() -> FilesScan {
    let (files, truncated) = walk_home();
    let scanned_files = files.len() as u64;
    let scanned_bytes: u64 = files.iter().map(|f| f.1).sum();

    let mut sorted = files.clone();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    let largest: Vec<BigFile> = sorted
        .iter()
        .take(50)
        .map(|(p, b, m)| to_big_file(p, *b, *m))
        .collect();

    let duplicates = find_duplicates(&files);
    FilesScan {
        scanned_files,
        scanned_bytes,
        truncated,
        largest,
        duplicates,
    }
}

pub fn partial_hash(path: &Path, size: u64) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&size.to_le_bytes());
    let chunk = 64 * 1024u64;
    let mut buf = vec![0u8; chunk as usize];
    let head = file.read(&mut buf).ok()?;
    hasher.update(&buf[..head]);
    if size > chunk * 2 {
        use std::io::{Seek, SeekFrom};
        if file.seek(SeekFrom::End(-(chunk as i64))).is_ok() {
            let tail = file.read(&mut buf).ok()?;
            hasher.update(&buf[..tail]);
        }
    }
    Some(hasher.finalize_hex())
}

pub fn full_hash(path: &Path) -> Option<String> {
    let mut file = std::fs::File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hasher.finalize_hex())
}

fn hash_parallel(
    candidates: Vec<(PathBuf, u64, Option<i64>)>,
    full: bool,
) -> Vec<(String, PathBuf, u64, Option<i64>)> {
    if candidates.is_empty() {
        return Vec::new();
    }
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8);
    let (tx, rx) = mpsc::channel::<(String, PathBuf, u64, Option<i64>)>();
    let chunks: Vec<Vec<_>> = {
        let mut buckets: Vec<Vec<_>> = (0..threads).map(|_| Vec::new()).collect();
        for (i, item) in candidates.into_iter().enumerate() {
            buckets[i % threads].push(item);
        }
        buckets
    };
    let mut handles = Vec::new();
    for bucket in chunks {
        if bucket.is_empty() {
            continue;
        }
        let tx = tx.clone();
        handles.push(std::thread::spawn(move || {
            for (path, size, modified) in bucket {
                let hash = if full {
                    full_hash(&path)
                } else {
                    partial_hash(&path, size)
                };
                if let Some(h) = hash {
                    let _ = tx.send((h, path, size, modified));
                }
            }
        }));
    }
    drop(tx);
    let results: Vec<_> = rx.iter().collect();
    for h in handles {
        let _ = h.join();
    }
    results
}

pub fn find_duplicates(files: &[(PathBuf, u64, Option<i64>)]) -> Vec<DuplicateGroup> {
    // 1) group by size
    let mut by_size: HashMap<u64, Vec<(PathBuf, u64, Option<i64>)>> = HashMap::new();
    for f in files {
        if f.1 >= MIN_DUPLICATE_SIZE {
            by_size.entry(f.1).or_default().push(f.clone());
        }
    }
    let candidates: Vec<_> = by_size
        .into_values()
        .filter(|g| g.len() > 1)
        .flatten()
        .collect();

    // 2) partial hash
    let partial = hash_parallel(candidates, false);
    let mut by_partial: HashMap<(u64, String), Vec<(PathBuf, u64, Option<i64>)>> = HashMap::new();
    for (hash, path, size, modified) in partial {
        by_partial
            .entry((size, hash))
            .or_default()
            .push((path, size, modified));
    }
    let candidates: Vec<_> = by_partial
        .into_values()
        .filter(|g| g.len() > 1)
        .flatten()
        .collect();

    // 3) full hash
    let full = hash_parallel(candidates, true);
    let mut by_full: HashMap<(u64, String), Vec<BigFile>> = HashMap::new();
    for (hash, path, size, modified) in full {
        by_full
            .entry((size, hash))
            .or_default()
            .push(to_big_file(&path, size, modified));
    }
    let mut groups: Vec<DuplicateGroup> = by_full
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|((size, hash), mut files)| {
            files.sort_by(|a, b| a.path.cmp(&b.path));
            let wasted = size.saturating_mul((files.len() - 1) as u64);
            DuplicateGroup {
                hash,
                bytes_each: size,
                files,
                wasted_bytes: wasted,
            }
        })
        .collect();
    groups.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes));
    groups.truncate(100);
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_grouped_by_content() {
        let dir = std::env::temp_dir().join(format!("arch-sweep-dup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let content = vec![7u8; 2 * 1024 * 1024];
        let mut other = content.clone();
        other[1_500_000] = 9; // same size, different middle: partial hash may match, full must differ
        std::fs::write(dir.join("a.bin"), &content).unwrap();
        std::fs::write(dir.join("b.bin"), &content).unwrap();
        std::fs::write(dir.join("c.bin"), &other).unwrap();
        std::fs::write(dir.join("small.bin"), vec![1u8; 100]).unwrap();
        let files: Vec<(PathBuf, u64, Option<i64>)> = ["a.bin", "b.bin", "c.bin", "small.bin"]
            .iter()
            .map(|n| {
                let p = dir.join(n);
                let size = std::fs::metadata(&p).unwrap().len();
                (p, size, None)
            })
            .collect();
        let groups = find_duplicates(&files);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].files.len(), 2);
        assert_eq!(groups[0].wasted_bytes, 2 * 1024 * 1024);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
