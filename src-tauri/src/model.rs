use serde::Serialize;

#[derive(Serialize, Clone, Debug, Default)]
pub struct Dashboard {
    pub distro: String,
    pub distro_id: String,
    pub is_arch_based: bool,
    pub kernel: String,
    pub hostname: String,
    pub home: String,
    pub disk_total: u64,
    pub disk_used: u64,
    pub disk_free: u64,
    pub home_total: u64,
    pub home_used: u64,
    pub home_free: u64,
    pub mem_total: u64,
    pub mem_available: u64,
    pub cleanable_bytes: u64,
    pub packages_count: usize,
    pub packages_bytes: u64,
    pub likely_unused_count: usize,
    pub pacman_available: bool,
    pub flatpak_available: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct CleanItem {
    pub id: String,
    pub label: String,
    pub path: String,
    pub bytes: u64,
    pub files: u64,
    pub detail: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct CleanCategory {
    pub id: String,
    pub title_ar: String,
    pub title_en: String,
    pub desc_ar: String,
    pub desc_en: String,
    pub bytes: u64,
    pub files: u64,
    pub items: Vec<CleanItem>,
    /// "user" = delete files directly, "pkexec" = privileged command,
    /// "command" = unprivileged external command, "unavailable" = cannot run.
    pub action: String,
    pub command_preview: String,
    pub unavailable_reason_ar: String,
    pub unavailable_reason_en: String,
    pub default_checked: bool,
    pub caution: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct ActionResult {
    pub ok: bool,
    pub message_ar: String,
    pub message_en: String,
    pub freed_bytes: u64,
    pub output: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub version: String,
    pub description: String,
    pub source: String, // "pacman" | "aur" | "flatpak"
    pub size_bytes: u64,
    pub install_date: Option<i64>,
    pub last_used: Option<i64>,
    pub usage: String, // "unused" | "rare" | "active" | "unknown"
    pub usage_score: i32,
    pub reasons: Vec<String>, // reason codes, translated by the UI
    pub running: bool,
    pub protected: bool,
    pub protect_reason_ar: String,
    pub protect_reason_en: String,
    pub icon_path: Option<String>,
    pub desktop_file: Option<String>,
    pub required_by: Vec<String>,
    pub groups: Vec<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct UninstallPreview {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub source: String,
    pub command_preview: String,
    pub required_by: Vec<String>,
    pub also_removed: Vec<String>,
    pub freed_bytes: u64,
    pub protected: bool,
    pub protect_reason_ar: String,
    pub protect_reason_en: String,
    pub warning_ar: String,
    pub warning_en: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct BigFile {
    pub path: String,
    pub name: String,
    pub bytes: u64,
    pub modified: Option<i64>,
}

#[derive(Serialize, Clone, Debug)]
pub struct DuplicateGroup {
    pub hash: String,
    pub bytes_each: u64,
    pub files: Vec<BigFile>,
    pub wasted_bytes: u64,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct FilesScan {
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub truncated: bool,
    pub largest: Vec<BigFile>,
    pub duplicates: Vec<DuplicateGroup>,
}
