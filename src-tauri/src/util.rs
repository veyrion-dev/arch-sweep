use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Home directory. ARCH_SWEEP_HOME overrides it (used by tests / self-test).
pub fn home_dir() -> PathBuf {
    if let Ok(h) = std::env::var("ARCH_SWEEP_HOME") {
        if !h.trim().is_empty() {
            return PathBuf::from(h);
        }
    }
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/home"))
}

pub fn cache_dir() -> PathBuf {
    home_dir().join(".cache")
}

pub fn data_dir() -> PathBuf {
    home_dir().join(".local/share/arch-sweep")
}

pub fn trash_dir() -> PathBuf {
    home_dir().join(".local/share/Trash")
}

/// Binary lookup honouring PATH; ARCH_SWEEP_<NAME> can override a tool path
/// (used by tests with a fake pacman).
pub fn tool_path(name: &str) -> Option<PathBuf> {
    let env_key = format!("ARCH_SWEEP_{}", name.to_uppercase().replace('-', "_"));
    if let Ok(p) = std::env::var(&env_key) {
        let pb = PathBuf::from(&p);
        if pb.exists() {
            return Some(pb);
        }
    }
    let path_var = std::env::var("PATH").unwrap_or_default();
    for dir in path_var.split(':') {
        if dir.is_empty() {
            continue;
        }
        let candidate = Path::new(dir).join(name);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    None
}

pub fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

pub struct CmdOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub code: Option<i32>,
}

/// Run a command with a fixed argument list (never through a shell).
pub fn run(program: &Path, args: &[&str]) -> Result<CmdOutput, String> {
    let out = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| format!("{}: {}", program.display(), e))?;
    Ok(CmdOutput {
        success: out.status.success(),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
        code: out.status.code(),
    })
}

pub fn run_tool(name: &str, args: &[&str]) -> Result<CmdOutput, String> {
    let path = tool_path(name).ok_or_else(|| format!("{} not found", name))?;
    run(&path, args)
}

/// Recursive size + file count. Does not follow symlinks.
pub fn dir_size(path: &Path) -> (u64, u64) {
    let mut bytes: u64 = 0;
    let mut files: u64 = 0;
    let mut stack: Vec<PathBuf> = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let ft = match entry.file_type() {
                Ok(f) => f,
                Err(_) => continue,
            };
            if ft.is_dir() {
                stack.push(entry.path());
            } else if ft.is_file() {
                if let Ok(m) = entry.metadata() {
                    bytes = bytes.saturating_add(m.len());
                    files += 1;
                }
            }
        }
    }
    (bytes, files)
}

/// Parse sizes like "123.45 MiB", "4.00 KiB", "1.2 GB", "512 B".
pub fn parse_size(s: &str) -> u64 {
    let s = s.trim();
    let mut num = String::new();
    let mut unit = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            if unit.is_empty() {
                num.push(ch);
            }
        } else if ch.is_ascii_alphabetic() {
            unit.push(ch);
        }
    }
    let value: f64 = num.parse().unwrap_or(0.0);
    let mult: f64 = match unit.to_lowercase().as_str() {
        "b" | "" => 1.0,
        "kib" | "kb" | "k" => 1024.0,
        "mib" | "mb" | "m" => 1024.0 * 1024.0,
        "gib" | "gb" | "g" => 1024.0 * 1024.0 * 1024.0,
        "tib" | "tb" | "t" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    (value * mult) as u64
}

pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn month_number(name: &str) -> Option<u32> {
    match &name.to_lowercase()[..3.min(name.len())] {
        "jan" => Some(1),
        "feb" => Some(2),
        "mar" => Some(3),
        "apr" => Some(4),
        "may" => Some(5),
        "jun" => Some(6),
        "jul" => Some(7),
        "aug" => Some(8),
        "sep" => Some(9),
        "oct" => Some(10),
        "nov" => Some(11),
        "dec" => Some(12),
        _ => None,
    }
}

/// Parse pacman install dates: "Sat 28 Dec 2024 03:12:45 PM EET" (C locale),
/// also tolerates "28 Dec 2024 15:12:45".
pub fn parse_pacman_date(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.split_whitespace().collect();
    let mut day: Option<u32> = None;
    let mut month: Option<u32> = None;
    let mut year: Option<i64> = None;
    let mut hour: i64 = 0;
    let mut minute: i64 = 0;
    let mut second: i64 = 0;
    let mut pm = false;
    let mut am = false;
    for part in &parts {
        if let Some(m) = month_number(part) {
            if part.chars().all(|c| c.is_ascii_alphabetic()) && part.len() >= 3 {
                month = Some(m);
                continue;
            }
        }
        if part.contains(':') {
            let t: Vec<&str> = part.split(':').collect();
            if t.len() >= 2 {
                hour = t[0].parse().unwrap_or(0);
                minute = t[1].parse().unwrap_or(0);
                if t.len() >= 3 {
                    second = t[2].parse().unwrap_or(0);
                }
            }
            continue;
        }
        let upper = part.to_uppercase();
        if upper == "PM" {
            pm = true;
            continue;
        }
        if upper == "AM" {
            am = true;
            continue;
        }
        if let Ok(n) = part.parse::<i64>() {
            if n > 1900 && n < 2200 {
                year = Some(n);
            } else if n >= 1 && n <= 31 && day.is_none() {
                day = Some(n as u32);
            }
        }
    }
    let (d, m, y) = (day?, month?, year?);
    if pm && hour < 12 {
        hour += 12;
    }
    if am && hour == 12 {
        hour = 0;
    }
    Some(days_from_civil(y, m, d) * 86400 + hour * 3600 + minute * 60 + second)
}

/// Parse ISO timestamps from recently-used.xbel: 2024-12-28T15:12:45.123456Z
pub fn parse_iso_date(s: &str) -> Option<i64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: i64 = s.get(11..13)?.parse().ok()?;
    let minute: i64 = s.get(14..16)?.parse().ok()?;
    let second: i64 = s.get(17..19)?.parse().ok()?;
    Some(days_from_civil(year, month, day) * 86400 + hour * 3600 + minute * 60 + second)
}

pub fn parse_os_release(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        if let Some((k, v)) = line.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
        }
    }
    map
}

/// Append an operation line to ~/.local/share/arch-sweep/operations.log
pub fn log_operation(action: &str, detail: &str, result: &str) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("operations.log");
    let line = format!(
        "{} | {} | {} | {}\n",
        now_epoch(),
        action,
        detail.replace('\n', " "),
        result.replace('\n', " ")
    );
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = f.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("512 B"), 512);
        assert_eq!(parse_size("4.00 KiB"), 4096);
        assert_eq!(parse_size("123.45 MiB"), (123.45 * 1048576.0) as u64);
        assert_eq!(parse_size("1.50 GiB"), (1.5 * 1073741824.0) as u64);
        assert_eq!(parse_size("0.00 B"), 0);
    }

    #[test]
    fn pacman_dates() {
        // 2024-12-28 15:12:45 UTC-ish (timezone ignored by design)
        let ts = parse_pacman_date("Sat 28 Dec 2024 03:12:45 PM EET").unwrap();
        assert_eq!(
            ts,
            days_from_civil(2024, 12, 28) * 86400 + 15 * 3600 + 12 * 60 + 45
        );
        let ts2 = parse_pacman_date("Mon 01 Jan 2024 12:00:00 AM UTC").unwrap();
        assert_eq!(ts2, days_from_civil(2024, 1, 1) * 86400);
        assert!(parse_pacman_date("None").is_none());
    }

    #[test]
    fn iso_dates() {
        let ts = parse_iso_date("2024-12-28T15:12:45.123456Z").unwrap();
        assert_eq!(
            ts,
            days_from_civil(2024, 12, 28) * 86400 + 15 * 3600 + 12 * 60 + 45
        );
    }

    #[test]
    fn os_release() {
        let m = parse_os_release("NAME=\"CachyOS Linux\"\nID=cachyos\nID_LIKE=arch\n");
        assert_eq!(m.get("ID").unwrap(), "cachyos");
        assert_eq!(m.get("NAME").unwrap(), "CachyOS Linux");
    }
}
