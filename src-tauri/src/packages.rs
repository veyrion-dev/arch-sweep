//! pacman / AUR / Flatpak program inventory, usage estimation, protection
//! rules and uninstall preview/execution.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::model::{ActionResult, Program, UninstallPreview};
use crate::util;

#[derive(Clone, Debug, Default)]
pub struct PacmanPkg {
    pub name: String,
    pub version: String,
    pub description: String,
    pub size_bytes: u64,
    pub install_date: Option<i64>,
    pub required_by: Vec<String>,
    pub groups: Vec<String>,
    pub explicit: bool,
    pub foreign: bool,
}

/// Parse `pacman -Qi` output (blocks separated by blank lines).
pub fn parse_pacman_qi(output: &str) -> Vec<PacmanPkg> {
    let mut pkgs = Vec::new();
    let mut cur: Option<PacmanPkg> = None;
    let mut last_key = String::new();
    for line in output.lines() {
        if line.trim().is_empty() {
            if let Some(p) = cur.take() {
                if !p.name.is_empty() {
                    pkgs.push(p);
                }
            }
            last_key.clear();
            continue;
        }
        // Continuation lines are indented and have no "Key : value" shape
        // with a known key; pacman aligns keys in a fixed column.
        if let Some((key, value)) = split_key_value(line) {
            let pkg = cur.get_or_insert_with(PacmanPkg::default);
            last_key = key.clone();
            let value = value.trim().to_string();
            match key.as_str() {
                "Name" => pkg.name = value,
                "Version" => pkg.version = value,
                "Description" => pkg.description = value,
                "Installed Size" => pkg.size_bytes = util::parse_size(&value),
                "Install Date" => pkg.install_date = util::parse_pacman_date(&value),
                "Required By" => {
                    pkg.required_by = if value == "None" {
                        Vec::new()
                    } else {
                        value.split_whitespace().map(|s| s.to_string()).collect()
                    };
                }
                "Groups" => {
                    pkg.groups = if value == "None" {
                        Vec::new()
                    } else {
                        value.split_whitespace().map(|s| s.to_string()).collect()
                    };
                }
                _ => {}
            }
        } else if last_key == "Description" {
            if let Some(pkg) = cur.as_mut() {
                if !pkg.description.is_empty() {
                    pkg.description.push(' ');
                }
                pkg.description.push_str(line.trim());
            }
        }
    }
    if let Some(p) = cur.take() {
        if !p.name.is_empty() {
            pkgs.push(p);
        }
    }
    pkgs
}

fn split_key_value(line: &str) -> Option<(String, String)> {
    // pacman format: "Installed Size  : 123.45 MiB"
    let idx = line.find(" : ")?;
    let key = line[..idx].trim();
    // Keys are alphabetic words/spaces only and start at column 0.
    if key.is_empty()
        || line.starts_with(|c: char| c.is_whitespace())
        || !key.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
    {
        return None;
    }
    Some((key.to_string(), line[idx + 3..].to_string()))
}

pub fn pacman_available() -> bool {
    util::tool_path("pacman").is_some()
}

fn pacman(args: &[&str]) -> Result<util::CmdOutput, String> {
    util::run_tool("pacman", args)
}

fn name_set(args: &[&str]) -> HashSet<String> {
    match pacman(args) {
        Ok(out) => out
            .stdout
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        Err(_) => HashSet::new(),
    }
}

pub fn explicit_names() -> HashSet<String> {
    name_set(&["-Qeq"])
}

pub fn foreign_names() -> HashSet<String> {
    name_set(&["-Qmq"])
}

pub fn orphan_names() -> Vec<String> {
    match pacman(&["-Qdtq"]) {
        Ok(out) => out
            .stdout
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}

pub fn all_pacman_packages() -> Vec<PacmanPkg> {
    let explicit = explicit_names();
    let foreign = foreign_names();
    let out = match pacman(&["-Qi"]) {
        Ok(o) => o.stdout,
        Err(_) => return Vec::new(),
    };
    let mut pkgs = parse_pacman_qi(&out);
    for p in &mut pkgs {
        p.explicit = explicit.contains(&p.name);
        p.foreign = foreign.contains(&p.name);
    }
    pkgs
}

// ---------------------------------------------------------------- protection

const PROTECTED_EXACT: &[&str] = &[
    "base",
    "linux",
    "linux-lts",
    "linux-zen",
    "linux-hardened",
    "systemd",
    "systemd-libs",
    "systemd-sysvcompat",
    "pacman",
    "pacman-mirrorlist",
    "sudo",
    "bash",
    "glibc",
    "coreutils",
    "filesystem",
    "gcc-libs",
    "mkinitcpio",
    "dbus",
    "dbus-broker",
    "polkit",
    "udev",
    "kmod",
    "util-linux",
    "shadow",
    "pam",
    "openssl",
    "ca-certificates",
    "networkmanager",
    "mesa",
    "xorg-server",
    "xorg-xwayland",
    "wayland",
    "libinput",
    "seatd",
    "sddm",
    "gdm",
    "lightdm",
    "plasma-desktop",
    "kwin",
    "gnome-shell",
    "mutter",
    "grub",
    "efibootmgr",
    "linux-firmware",
    "amd-ucode",
    "intel-ucode",
    "pipewire",
    "wireplumber",
    "alsa-lib",
    "archlinux-keyring",
    "cachyos-keyring",
    "cachyos-mirrorlist",
    "cachyos-settings",
    "cachyos-hooks",
    "limine",
    "systemd-boot",
];

const PROTECTED_PREFIXES: &[&str] = &[
    "linux-cachyos",
    "linux-api-headers",
    "nvidia",
    "xf86-video",
    "xf86-input",
    "vulkan-",
    "mesa-",
    "lib32-mesa",
    "lib32-nvidia",
    "systemd-",
    "plasma-",
    "kwin-",
    "grub-",
    "mkinitcpio-",
    "cachyos-",
    "pipewire-",
    "lib32-systemd",
];

/// Returns Some((reason_ar, reason_en)) if the package must not be removed
/// from this app.
pub fn protection_reason(name: &str, groups: &[String]) -> Option<(String, String)> {
    if groups.iter().any(|g| g == "base") {
        return Some((
            "حزمة من مجموعة base الأساسية للنظام".to_string(),
            "Member of the base system group".to_string(),
        ));
    }
    if PROTECTED_EXACT.contains(&name) {
        return Some((
            "حزمة نظام حرجة؛ إزالتها قد تمنع إقلاع الجهاز أو تسجيل الدخول".to_string(),
            "Critical system package; removing it may break boot or login".to_string(),
        ));
    }
    for prefix in PROTECTED_PREFIXES {
        if name.starts_with(prefix) {
            return Some((
                "حزمة نظام/تعريف/بيئة سطح مكتب أساسية محمية".to_string(),
                "Protected system/driver/desktop-core package".to_string(),
            ));
        }
    }
    None
}

// ------------------------------------------------------------ desktop files

#[derive(Clone, Debug, Default)]
pub struct DesktopEntry {
    pub file: String,
    pub name: String,
    pub name_ar: String,
    pub icon: String,
    pub exec_path: String,
    pub exec_base: String,
    pub no_display: bool,
}

pub fn parse_desktop_file(content: &str, file: &str) -> Option<DesktopEntry> {
    let mut entry = DesktopEntry {
        file: file.to_string(),
        ..Default::default()
    };
    let mut in_entry = false;
    let mut is_application = false;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim();
            match key.trim() {
                "Type" => is_application = value == "Application",
                "Name" => entry.name = value.to_string(),
                "Name[ar]" => entry.name_ar = value.to_string(),
                "Icon" => entry.icon = value.to_string(),
                "NoDisplay" => entry.no_display = value.eq_ignore_ascii_case("true"),
                "Exec" => {
                    let first = value
                        .split_whitespace()
                        .find(|t| !t.contains('=') || t.starts_with('/'))
                        .unwrap_or("");
                    let cleaned = first.trim_matches('"');
                    entry.exec_path = cleaned.to_string();
                    entry.exec_base = Path::new(cleaned)
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                }
                _ => {}
            }
        }
    }
    if is_application && !entry.name.is_empty() {
        Some(entry)
    } else {
        None
    }
}

pub fn desktop_entries() -> Vec<DesktopEntry> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
        util::home_dir().join(".local/share/applications"),
        util::home_dir().join(".local/share/flatpak/exports/share/applications"),
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    ];
    if let Ok(extra) = std::env::var("ARCH_SWEEP_APPLICATIONS_DIR") {
        dirs.insert(0, PathBuf::from(extra));
    }
    let mut entries = Vec::new();
    for dir in dirs {
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for item in rd.flatten() {
                let path = item.path();
                if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                    if let Ok(content) = std::fs::read_to_string(&path) {
                        if let Some(e) = parse_desktop_file(&content, &path.to_string_lossy()) {
                            entries.push(e);
                        }
                    }
                }
            }
        }
    }
    entries
}

/// Resolve an icon name to a file on disk (png/svg) in the usual themes.
pub fn find_icon(icon: &str) -> Option<String> {
    if icon.is_empty() {
        return None;
    }
    if icon.starts_with('/') {
        if Path::new(icon).exists() {
            return Some(icon.to_string());
        }
        return None;
    }
    let sizes = ["128x128", "96x96", "64x64", "48x48", "scalable", "256x256"];
    let roots = ["/usr/share/icons/hicolor", "/usr/share/pixmaps"];
    for root in roots {
        for size in sizes {
            for ext in ["png", "svg"] {
                let p = format!("{}/{}/apps/{}.{}", root, size, icon, ext);
                if Path::new(&p).exists() {
                    return Some(p);
                }
            }
        }
        for ext in ["png", "svg", "xpm"] {
            let p = format!("{}/{}.{}", root, icon, ext);
            if Path::new(&p).exists() {
                return Some(p);
            }
        }
    }
    let flatpak_icon = format!(
        "/var/lib/flatpak/exports/share/icons/hicolor/128x128/apps/{}.png",
        icon
    );
    if Path::new(&flatpak_icon).exists() {
        return Some(flatpak_icon);
    }
    None
}

/// Batch `pacman -Qo` for executable paths: path -> owning package.
pub fn owners_of(paths: &[String]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if paths.is_empty() || !pacman_available() {
        return map;
    }
    for chunk in paths.chunks(200) {
        let mut args: Vec<&str> = vec!["-Qo"];
        args.extend(chunk.iter().map(|s| s.as_str()));
        if let Ok(out) = pacman(&args) {
            for line in out.stdout.lines() {
                // "/usr/bin/firefox is owned by firefox 128.0-1"
                if let Some((file, rest)) = line.split_once(" is owned by ") {
                    if let Some(pkg) = rest.split_whitespace().next() {
                        map.insert(file.trim().to_string(), pkg.to_string());
                    }
                }
            }
        }
    }
    map
}

// ------------------------------------------------------------- usage signals

/// Parse ~/.local/share/recently-used.xbel -> desktop file basename -> last used.
pub fn recently_used() -> HashMap<String, i64> {
    let mut map: HashMap<String, i64> = HashMap::new();
    let path = util::home_dir().join(".local/share/recently-used.xbel");
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return map,
    };
    // Each <bookmark ... visited="ISO"> contains
    // <mime:application name="firefox.desktop" .../> or exec='...'.
    for chunk in content.split("<bookmark") {
        let visited = extract_attr(chunk, "visited=\"").and_then(|v| util::parse_iso_date(&v));
        let visited = match visited {
            Some(v) => v,
            None => continue,
        };
        if let Some(app) = extract_attr(chunk, "name=\"") {
            if app.ends_with(".desktop") {
                let key = Path::new(&app)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or(app);
                let e = map.entry(key).or_insert(0);
                if visited > *e {
                    *e = visited;
                }
            }
        }
    }
    map
}

fn extract_attr(text: &str, marker: &str) -> Option<String> {
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub fn running_processes() -> HashSet<String> {
    let mut set = HashSet::new();
    if let Ok(rd) = std::fs::read_dir("/proc") {
        for item in rd.flatten() {
            let name = item.file_name().to_string_lossy().to_string();
            if !name.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(comm) = std::fs::read_to_string(item.path().join("comm")) {
                set.insert(comm.trim().to_string());
            }
            if let Ok(exe) = std::fs::read_link(item.path().join("exe")) {
                if let Some(base) = exe.file_name() {
                    set.insert(base.to_string_lossy().to_string());
                }
            }
        }
    }
    set
}

pub struct UsageEstimate {
    pub usage: String,
    pub score: i32,
    pub reasons: Vec<String>,
    pub last_used: Option<i64>,
}

/// Estimate usage from signals. This is a heuristic, never a certainty:
/// atime is often relatime, and CLI tools leave few traces.
pub fn estimate_usage(
    install_date: Option<i64>,
    exec_atime: Option<i64>,
    recent_used: Option<i64>,
    running: bool,
    now: i64,
) -> UsageEstimate {
    let day = 86400i64;
    let mut reasons: Vec<String> = Vec::new();
    let mut last_used: Option<i64> = None;
    for candidate in [recent_used, exec_atime] {
        if let Some(ts) = candidate {
            if ts > 0 && ts <= now + day {
                last_used = Some(last_used.map(|l: i64| l.max(ts)).unwrap_or(ts));
            }
        }
    }
    if running {
        reasons.push("running_now".to_string());
        return UsageEstimate {
            usage: "active".to_string(),
            score: 100,
            reasons,
            last_used: Some(now),
        };
    }
    let installed_days_ago = install_date.map(|d| (now - d) / day);
    match last_used {
        Some(ts) => {
            let days_ago = (now - ts) / day;
            if recent_used.is_some() {
                reasons.push("in_recently_used".to_string());
            }
            if exec_atime.is_some() {
                reasons.push("exec_atime".to_string());
            }
            if days_ago <= 14 {
                reasons.push("used_last_2_weeks".to_string());
                UsageEstimate {
                    usage: "active".into(),
                    score: 85,
                    reasons,
                    last_used,
                }
            } else if days_ago <= 60 {
                reasons.push("used_last_2_months".to_string());
                UsageEstimate {
                    usage: "rare".into(),
                    score: 45,
                    reasons,
                    last_used,
                }
            } else if days_ago <= 180 {
                reasons.push("not_used_2_6_months".to_string());
                UsageEstimate {
                    usage: "rare".into(),
                    score: 25,
                    reasons,
                    last_used,
                }
            } else {
                reasons.push("not_used_over_6_months".to_string());
                UsageEstimate {
                    usage: "unused".into(),
                    score: 8,
                    reasons,
                    last_used,
                }
            }
        }
        None => {
            reasons.push("no_usage_trace".to_string());
            match installed_days_ago {
                Some(d) if d > 180 => {
                    reasons.push("installed_long_ago".to_string());
                    UsageEstimate {
                        usage: "unused".into(),
                        score: 12,
                        reasons,
                        last_used: None,
                    }
                }
                Some(d) if d > 60 => {
                    reasons.push("installed_months_ago".to_string());
                    UsageEstimate {
                        usage: "rare".into(),
                        score: 35,
                        reasons,
                        last_used: None,
                    }
                }
                Some(_) => {
                    reasons.push("recently_installed".to_string());
                    UsageEstimate {
                        usage: "unknown".into(),
                        score: 50,
                        reasons,
                        last_used: None,
                    }
                }
                None => UsageEstimate {
                    usage: "unknown".into(),
                    score: 50,
                    reasons,
                    last_used: None,
                },
            }
        }
    }
}

// ------------------------------------------------------------------- listing

pub fn list_programs() -> Vec<Program> {
    let now = util::now_epoch();
    let pkgs = all_pacman_packages();
    let explicit: Vec<&PacmanPkg> = pkgs.iter().filter(|p| p.explicit).collect();
    let entries = desktop_entries();
    let recent = recently_used();
    let running = running_processes();

    // Resolve Exec binaries to absolute paths, then ask pacman who owns them.
    let mut exec_paths: Vec<String> = Vec::new();
    for e in &entries {
        if let Some(abs) = resolve_exec(&e.exec_path) {
            exec_paths.push(abs);
        }
    }
    exec_paths.sort();
    exec_paths.dedup();
    let owners = owners_of(&exec_paths);

    // package name -> best desktop entry
    let mut by_package: HashMap<String, &DesktopEntry> = HashMap::new();
    for e in &entries {
        if e.no_display {
            continue;
        }
        if let Some(abs) = resolve_exec(&e.exec_path) {
            if let Some(owner) = owners.get(&abs) {
                by_package.entry(owner.clone()).or_insert(e);
                continue;
            }
        }
        // Fallbacks: Exec basename or desktop filename equals package name.
        let stem = Path::new(&e.file)
            .file_stem()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        for p in &explicit {
            if p.name == e.exec_base || p.name.to_lowercase() == stem {
                by_package.entry(p.name.clone()).or_insert(e);
            }
        }
    }

    let mut programs: Vec<Program> = Vec::new();
    for p in explicit {
        let entry = by_package.get(&p.name).copied();
        let (display_name, icon_path, desktop_file, exec_base) = match entry {
            Some(e) => (
                if !e.name_ar.is_empty() {
                    e.name_ar.clone()
                } else {
                    e.name.clone()
                },
                find_icon(&e.icon),
                Some(e.file.clone()),
                e.exec_base.clone(),
            ),
            None => (p.name.clone(), None, None, p.name.clone()),
        };
        let exec_atime = resolve_exec(&exec_base).and_then(|abs| {
            std::fs::metadata(&abs)
                .and_then(|m| m.accessed())
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
        });
        let recent_used = desktop_file.as_ref().and_then(|f| {
            let base = Path::new(f)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())?;
            recent.get(&base).copied()
        });
        let is_running = running.contains(&exec_base) || running.contains(&p.name);
        let est = estimate_usage(p.install_date, exec_atime, recent_used, is_running, now);
        let protection = protection_reason(&p.name, &p.groups);
        programs.push(Program {
            id: format!("pacman:{}", p.name),
            name: p.name.clone(),
            display_name,
            version: p.version.clone(),
            description: p.description.clone(),
            source: if p.foreign {
                "aur".into()
            } else {
                "pacman".into()
            },
            size_bytes: p.size_bytes,
            install_date: p.install_date,
            last_used: est.last_used,
            usage: est.usage,
            usage_score: est.score,
            reasons: est.reasons,
            running: is_running,
            protected: protection.is_some(),
            protect_reason_ar: protection.as_ref().map(|r| r.0.clone()).unwrap_or_default(),
            protect_reason_en: protection.as_ref().map(|r| r.1.clone()).unwrap_or_default(),
            icon_path,
            desktop_file,
            required_by: p.required_by.clone(),
            groups: p.groups.clone(),
        });
    }

    programs.extend(list_flatpak_programs(&entries, &recent, &running, now));
    programs.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    programs
}

fn resolve_exec(exec: &str) -> Option<String> {
    if exec.is_empty() {
        return None;
    }
    if exec.starts_with('/') {
        if Path::new(exec).exists() {
            return Some(exec.to_string());
        }
        return None;
    }
    for dir in ["/usr/bin", "/usr/local/bin", "/bin"] {
        let p = format!("{}/{}", dir, exec);
        if Path::new(&p).exists() {
            return Some(p);
        }
    }
    util::tool_path(exec).map(|p| p.to_string_lossy().to_string())
}

pub fn flatpak_available() -> bool {
    util::tool_path("flatpak").is_some()
}

fn list_flatpak_programs(
    entries: &[DesktopEntry],
    recent: &HashMap<String, i64>,
    running: &HashSet<String>,
    now: i64,
) -> Vec<Program> {
    if !flatpak_available() {
        return Vec::new();
    }
    let out = match util::run_tool(
        "flatpak",
        &[
            "list",
            "--app",
            "--columns=application,name,version,size,installation",
        ],
    ) {
        Ok(o) => o.stdout,
        Err(_) => return Vec::new(),
    };
    let mut programs = Vec::new();
    for line in out.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 4 {
            continue;
        }
        let app_id = cols[0].trim().to_string();
        let name = cols[1].trim().to_string();
        let version = cols[2].trim().to_string();
        let size = util::parse_size(cols[3].trim());
        let entry = entries.iter().find(|e| {
            Path::new(&e.file)
                .file_stem()
                .map(|s| s.to_string_lossy() == app_id)
                .unwrap_or(false)
        });
        let desktop_file = entry.map(|e| e.file.clone());
        let icon_path = entry.and_then(|e| find_icon(&e.icon));
        let recent_used = recent.get(&format!("{}.desktop", app_id)).copied();
        let is_running = running.iter().any(|r| r.contains(&app_id));
        let est = estimate_usage(None, None, recent_used, is_running, now);
        programs.push(Program {
            id: format!("flatpak:{}", app_id),
            name: app_id.clone(),
            display_name: if name.is_empty() { app_id } else { name },
            version,
            description: String::new(),
            source: "flatpak".into(),
            size_bytes: size,
            install_date: None,
            last_used: est.last_used,
            usage: est.usage,
            usage_score: est.score,
            reasons: est.reasons,
            running: is_running,
            protected: false,
            protect_reason_ar: String::new(),
            protect_reason_en: String::new(),
            icon_path,
            desktop_file,
            required_by: Vec::new(),
            groups: Vec::new(),
        });
    }
    programs
}

// --------------------------------------------------------------- uninstalling

fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() < 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+' | '@'))
}

pub fn preview_uninstall(id: &str) -> Result<UninstallPreview, String> {
    let (source, name) = id
        .split_once(':')
        .ok_or_else(|| "bad program id".to_string())?;
    if !valid_package_name(name) {
        return Err("invalid package name".to_string());
    }
    if source == "flatpak" {
        let size = list_flatpak_programs(&[], &HashMap::new(), &HashSet::new(), util::now_epoch())
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.size_bytes)
            .unwrap_or(0);
        return Ok(UninstallPreview {
            id: id.to_string(),
            name: name.to_string(),
            display_name: name.to_string(),
            source: "flatpak".into(),
            command_preview: format!("flatpak uninstall -y {}", name),
            required_by: Vec::new(),
            also_removed: Vec::new(),
            freed_bytes: size,
            protected: false,
            protect_reason_ar: String::new(),
            protect_reason_en: String::new(),
            warning_ar: "سيُحذف التطبيق فقط؛ بياناته في ~/.var/app تبقى حتى تحذفها بنفسك."
                .to_string(),
            warning_en:
                "Only the app is removed; its data in ~/.var/app stays until you delete it."
                    .to_string(),
        });
    }

    let pkgs = all_pacman_packages();
    let pkg = pkgs
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| format!("package not installed: {}", name))?;
    let protection = protection_reason(&pkg.name, &pkg.groups);

    // Dry-run the removal transaction to see what else would go.
    let mut also_removed: Vec<String> = Vec::new();
    let mut freed = pkg.size_bytes;
    if let Ok(out) = pacman(&["-Rns", "--print", "--print-format", "%n", name]) {
        for line in out.stdout.lines() {
            let n = line.trim().to_string();
            if !n.is_empty() && n != name {
                if let Some(dep) = pkgs.iter().find(|p| p.name == n) {
                    freed = freed.saturating_add(dep.size_bytes);
                }
                also_removed.push(n);
            }
        }
    }

    let warning = if !pkg.required_by.is_empty() {
        (
            format!(
                "تنبيه: {} حزمة تعتمد على هذا البرنامج؛ pacman سيرفض الإزالة أو سيطلب إزالتها معه. لن نستخدم الحذف المتسلسل أبدًا.",
                pkg.required_by.len()
            ),
            format!(
                "Warning: {} package(s) depend on this program; pacman will refuse or ask to remove them too. Cascade removal is never used.",
                pkg.required_by.len()
            ),
        )
    } else if !also_removed.is_empty() {
        (
            "ستُزال أيضًا التبعيات التي لم تعد مطلوبة من أي برنامج آخر.".to_string(),
            "Dependencies no longer needed by anything else will also be removed.".to_string(),
        )
    } else {
        (String::new(), String::new())
    };

    Ok(UninstallPreview {
        id: id.to_string(),
        name: name.to_string(),
        display_name: name.to_string(),
        source: if pkg.foreign {
            "aur".into()
        } else {
            "pacman".into()
        },
        command_preview: format!("pkexec pacman -Rns --noconfirm {}", name),
        required_by: pkg.required_by.clone(),
        also_removed,
        freed_bytes: freed,
        protected: protection.is_some(),
        protect_reason_ar: protection.as_ref().map(|r| r.0.clone()).unwrap_or_default(),
        protect_reason_en: protection.as_ref().map(|r| r.1.clone()).unwrap_or_default(),
        warning_ar: warning.0,
        warning_en: warning.1,
    })
}

pub fn uninstall(id: &str) -> ActionResult {
    let preview = match preview_uninstall(id) {
        Ok(p) => p,
        Err(e) => {
            return ActionResult {
                ok: false,
                message_ar: format!("تعذّرت المعاينة: {}", e),
                message_en: format!("Preview failed: {}", e),
                freed_bytes: 0,
                output: String::new(),
            }
        }
    };
    if preview.protected {
        util::log_operation(
            "uninstall-blocked",
            &preview.name,
            &preview.protect_reason_en,
        );
        return ActionResult {
            ok: false,
            message_ar: format!("محمي: {}", preview.protect_reason_ar),
            message_en: format!("Protected: {}", preview.protect_reason_en),
            freed_bytes: 0,
            output: String::new(),
        };
    }

    let result = if preview.source == "flatpak" {
        util::run_tool("flatpak", &["uninstall", "-y", &preview.name])
    } else {
        // pkexec shows the system password dialog; no shell is involved.
        util::run_tool("pkexec", &["pacman", "-Rns", "--noconfirm", &preview.name])
    };

    match result {
        Ok(out) if out.success => {
            util::log_operation(
                "uninstall",
                &format!("{} ({})", preview.name, preview.source),
                &format!("freed ~{} bytes", preview.freed_bytes),
            );
            ActionResult {
                ok: true,
                message_ar: format!("تم إلغاء تثبيت {}", preview.name),
                message_en: format!("{} uninstalled", preview.name),
                freed_bytes: preview.freed_bytes,
                output: out.stdout,
            }
        }
        Ok(out) => {
            let detail = if out.stderr.trim().is_empty() {
                out.stdout.clone()
            } else {
                out.stderr.clone()
            };
            util::log_operation("uninstall-failed", &preview.name, detail.trim());
            ActionResult {
                ok: false,
                message_ar: "فشل إلغاء التثبيت؛ لم يُحذف شيء أو توقفت العملية. راجع التفاصيل."
                    .to_string(),
                message_en:
                    "Uninstall failed; nothing was removed or the operation stopped. See details."
                        .to_string(),
                freed_bytes: 0,
                output: detail,
            }
        }
        Err(e) => ActionResult {
            ok: false,
            message_ar: format!("تعذّر تشغيل الأمر: {}", e),
            message_en: format!("Could not run command: {}", e),
            freed_bytes: 0,
            output: String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_QI: &str = "\
Name            : firefox
Version         : 128.0.3-1
Description     : Fast, Private & Safe Web Browser
Architecture    : x86_64
URL             : https://www.mozilla.org/firefox/
Licenses        : MPL-2.0
Groups          : None
Provides        : None
Depends On      : gtk3  libxt  mime-types  dbus-glib
Optional Deps   : None
Required By     : None
Conflicts With  : None
Replaces        : None
Installed Size  : 254.31 MiB
Packager        : Someone <someone@archlinux.org>
Build Date      : Sat 10 Aug 2024 01:00:00 AM EET
Install Date    : Sat 28 Dec 2024 03:12:45 PM EET
Install Reason  : Explicitly installed
Install Script  : No
Validated By    : Signature

Name            : linux-cachyos
Version         : 6.12.1-1
Description     : The Linux-cachyos kernel and modules
Groups          : None
Required By     : linux-cachyos-headers
Installed Size  : 182.50 MiB
Install Date    : Mon 01 Jan 2024 10:00:00 AM EET
";

    #[test]
    fn parse_qi() {
        let pkgs = parse_pacman_qi(SAMPLE_QI);
        assert_eq!(pkgs.len(), 2);
        assert_eq!(pkgs[0].name, "firefox");
        assert_eq!(pkgs[0].version, "128.0.3-1");
        assert_eq!(pkgs[0].size_bytes, (254.31 * 1048576.0) as u64);
        assert!(pkgs[0].required_by.is_empty());
        assert!(pkgs[0].install_date.is_some());
        assert_eq!(pkgs[1].required_by, vec!["linux-cachyos-headers"]);
    }

    #[test]
    fn protection() {
        assert!(protection_reason("linux-cachyos", &[]).is_some());
        assert!(protection_reason("systemd", &[]).is_some());
        assert!(protection_reason("pacman", &[]).is_some());
        assert!(protection_reason("nvidia-utils", &[]).is_some());
        assert!(protection_reason("plasma-desktop", &[]).is_some());
        assert!(protection_reason("firefox", &[]).is_none());
        assert!(protection_reason("htop", &[]).is_none());
        assert!(protection_reason("anything", &["base".to_string()]).is_some());
        assert!(protection_reason("gcc", &["base-devel".to_string()]).is_none());
    }

    #[test]
    fn usage_estimation() {
        let now = 1_800_000_000i64;
        let day = 86400;
        let running = estimate_usage(Some(now - 900 * day), None, None, true, now);
        assert_eq!(running.usage, "active");
        let recent = estimate_usage(Some(now - 900 * day), None, Some(now - 3 * day), false, now);
        assert_eq!(recent.usage, "active");
        let old = estimate_usage(
            Some(now - 900 * day),
            Some(now - 400 * day),
            None,
            false,
            now,
        );
        assert_eq!(old.usage, "unused");
        let no_trace_old = estimate_usage(Some(now - 400 * day), None, None, false, now);
        assert_eq!(no_trace_old.usage, "unused");
        let no_trace_new = estimate_usage(Some(now - 5 * day), None, None, false, now);
        assert_eq!(no_trace_new.usage, "unknown");
    }

    #[test]
    fn desktop_parse() {
        let content = "[Desktop Entry]\nType=Application\nName=Firefox\nName[ar]=فايرفوكس\nIcon=firefox\nExec=/usr/lib/firefox/firefox %u\n";
        let e = parse_desktop_file(content, "/usr/share/applications/firefox.desktop").unwrap();
        assert_eq!(e.name, "Firefox");
        assert_eq!(e.name_ar, "فايرفوكس");
        assert_eq!(e.exec_base, "firefox");
    }

    #[test]
    fn package_name_validation() {
        assert!(valid_package_name("firefox"));
        assert!(valid_package_name("lib32-glibc"));
        assert!(valid_package_name("org.mozilla.firefox"));
        assert!(!valid_package_name("firefox; rm -rf /"));
        assert!(!valid_package_name("../etc"));
        assert!(!valid_package_name(""));
    }
}
