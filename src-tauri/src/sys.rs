use std::path::Path;

use crate::clean;
use crate::model::Dashboard;
use crate::packages;
use crate::util;

fn df(path: &str) -> (u64, u64, u64) {
    // df -B1 --output=size,used,avail <path>
    if let Ok(out) = util::run_tool("df", &["-B1", "--output=size,used,avail", path]) {
        for line in out.stdout.lines().skip(1) {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() >= 3 {
                return (
                    cols[0].parse().unwrap_or(0),
                    cols[1].parse().unwrap_or(0),
                    cols[2].parse().unwrap_or(0),
                );
            }
        }
    }
    (0, 0, 0)
}

fn meminfo() -> (u64, u64) {
    let mut total = 0u64;
    let mut available = 0u64;
    if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("MemTotal:") {
                total = util::parse_size(rest.trim());
            } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
                available = util::parse_size(rest.trim());
            }
        }
    }
    (total, available)
}

pub fn dashboard() -> Dashboard {
    let os = std::fs::read_to_string("/etc/os-release")
        .map(|c| util::parse_os_release(&c))
        .unwrap_or_default();
    let distro = os
        .get("PRETTY_NAME")
        .cloned()
        .unwrap_or_else(|| "Linux".to_string());
    let distro_id = os.get("ID").cloned().unwrap_or_default();
    let id_like = os.get("ID_LIKE").cloned().unwrap_or_default();
    let is_arch_based = distro_id == "arch"
        || distro_id == "cachyos"
        || id_like.split_whitespace().any(|s| s == "arch");
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let home = util::home_dir();
    let (disk_total, disk_used, disk_free) = df("/");
    let (home_total, home_used, home_free) = df(&home.to_string_lossy());
    let (mem_total, mem_available) = meminfo();

    let cats = clean::scan_clean();
    let cleanable = clean::cleanable_total(&cats);

    let programs = packages::list_programs();
    let packages_bytes: u64 = programs.iter().map(|p| p.size_bytes).sum();
    let likely_unused = programs.iter().filter(|p| p.usage == "unused").count();

    Dashboard {
        distro,
        distro_id,
        is_arch_based,
        kernel,
        hostname,
        home: home.to_string_lossy().to_string(),
        disk_total,
        disk_used,
        disk_free,
        home_total,
        home_used,
        home_free,
        mem_total,
        mem_available,
        cleanable_bytes: cleanable,
        packages_count: programs.len(),
        packages_bytes,
        likely_unused_count: likely_unused,
        pacman_available: packages::pacman_available(),
        flatpak_available: packages::flatpak_available(),
    }
}

pub fn icon_data_uri(path: &str) -> Result<String, String> {
    let p = Path::new(path);
    // Only serve icons from system icon locations.
    let allowed = [
        "/usr/share/icons",
        "/usr/share/pixmaps",
        "/var/lib/flatpak/exports/share/icons",
    ];
    let canonical = p.canonicalize().map_err(|e| format!("{}: {}", path, e))?;
    let home_icons = util::home_dir().join(".local/share/icons");
    let in_home_icons = canonical.starts_with(&home_icons);
    if !in_home_icons && !allowed.iter().any(|root| canonical.starts_with(root)) {
        return Err("icon path not allowed".to_string());
    }
    let bytes = std::fs::read(&canonical).map_err(|e| e.to_string())?;
    if bytes.len() > 2 * 1024 * 1024 {
        return Err("icon too large".to_string());
    }
    let mime = match canonical
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .as_deref()
    {
        Some("svg") => "image/svg+xml",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => "image/png",
    };
    use base64::Engine;
    Ok(format!(
        "data:{};base64,{}",
        mime,
        base64::engine::general_purpose::STANDARD.encode(&bytes)
    ))
}
