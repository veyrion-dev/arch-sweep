//! Safe cleaning categories: scan first, preview, confirm, then execute.
//! User files are deleted only through safety.rs allow-listed roots;
//! system actions run through pkexec with fixed argument lists.

use std::collections::HashMap;
use std::path::Path;

use crate::model::{ActionResult, CleanCategory, CleanItem};
use crate::packages;
use crate::safety;
use crate::util;

fn item(id: &str, label: &str, path: &Path, detail: &str) -> CleanItem {
    let (bytes, files) = if path.is_dir() {
        util::dir_size(path)
    } else if path.exists() {
        (std::fs::metadata(path).map(|m| m.len()).unwrap_or(0), 1)
    } else {
        (0, 0)
    };
    CleanItem {
        id: id.to_string(),
        label: label.to_string(),
        path: path.to_string_lossy().to_string(),
        bytes,
        files,
        detail: detail.to_string(),
    }
}

fn category(
    id: &str,
    title_ar: &str,
    title_en: &str,
    desc_ar: &str,
    desc_en: &str,
    items: Vec<CleanItem>,
    action: &str,
    command_preview: &str,
    default_checked: bool,
    caution: bool,
) -> CleanCategory {
    let bytes = items.iter().map(|i| i.bytes).sum();
    let files = items.iter().map(|i| i.files).sum();
    CleanCategory {
        id: id.to_string(),
        title_ar: title_ar.to_string(),
        title_en: title_en.to_string(),
        desc_ar: desc_ar.to_string(),
        desc_en: desc_en.to_string(),
        bytes,
        files,
        items,
        action: action.to_string(),
        command_preview: command_preview.to_string(),
        unavailable_reason_ar: String::new(),
        unavailable_reason_en: String::new(),
        default_checked,
        caution,
    }
}

/// Reclaimable bytes in the pacman package cache if only the newest
/// version of each package is kept (what `paccache -rk1` would free,
/// approximately).
pub fn pacman_cache_reclaimable(dir: &Path) -> (u64, u64, u64) {
    // returns (total_bytes, reclaimable_bytes, file_count)
    let mut total = 0u64;
    let mut count = 0u64;
    let mut newest: HashMap<String, (u128, u64)> = HashMap::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.contains(".pkg.tar") {
                continue;
            }
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            total = total.saturating_add(meta.len());
            count += 1;
            if let Some(pkg) = package_name_from_cache_file(&name) {
                let mtime = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let slot = newest.entry(pkg).or_insert((0, 0));
                if mtime >= slot.0 {
                    *slot = (mtime, meta.len());
                }
            }
        }
    }
    let kept: u64 = newest.values().map(|v| v.1).sum();
    (total, total.saturating_sub(kept), count)
}

/// "firefox-128.0.3-1-x86_64.pkg.tar.zst" -> "firefox"
pub fn package_name_from_cache_file(filename: &str) -> Option<String> {
    let stem = filename.split(".pkg.tar").next()?;
    let parts: Vec<&str> = stem.rsplitn(4, '-').collect();
    if parts.len() < 4 {
        return None;
    }
    // parts: [arch, pkgrel, pkgver, name...]
    Some(parts[3].to_string())
}

pub fn journal_usage_bytes() -> u64 {
    if let Ok(out) = util::run_tool("journalctl", &["--disk-usage"]) {
        // "Archived and active journals take up 1.2G in the file system."
        for token in out.stdout.split_whitespace() {
            let cleaned = token.trim_end_matches('.');
            if cleaned
                .chars()
                .next()
                .map(|c| c.is_ascii_digit())
                .unwrap_or(false)
                && cleaned
                    .chars()
                    .last()
                    .map(|c| c.is_ascii_alphabetic())
                    .unwrap_or(false)
            {
                return util::parse_size(cleaned);
            }
        }
    }
    let (bytes, _) = util::dir_size(Path::new("/var/log/journal"));
    bytes
}

pub fn scan_clean() -> Vec<CleanCategory> {
    let home = util::home_dir();
    let cache = util::cache_dir();
    let mut cats: Vec<CleanCategory> = Vec::new();

    // Trash
    let trash = util::trash_dir();
    cats.push(category(
        "trash",
        "سلة المهملات",
        "Trash",
        "ملفات محذوفة ما زالت تشغل مساحة حتى تُفرغ السلة.",
        "Deleted files still occupying space until the trash is emptied.",
        vec![item("trash", "Trash", &trash, "~/.local/share/Trash")],
        "user",
        "",
        true,
        false,
    ));

    // Thumbnails
    let thumbs = cache.join("thumbnails");
    cats.push(category(
        "thumbnails",
        "مصغّرات الصور",
        "Image thumbnails",
        "صور مصغّرة يعيد مدير الملفات توليدها عند الحاجة.",
        "Preview thumbnails your file manager regenerates on demand.",
        vec![item(
            "thumbnails",
            "thumbnails",
            &thumbs,
            "~/.cache/thumbnails",
        )],
        "user",
        "",
        true,
        false,
    ));

    // AUR helper caches
    let mut aur_items = Vec::new();
    for helper in ["yay", "paru"] {
        let p = cache.join(helper);
        if p.exists() {
            aur_items.push(item(helper, helper, &p, &format!("~/.cache/{}", helper)));
        }
    }
    if !aur_items.is_empty() {
        cats.push(category(
            "aur-cache",
            "كاش مساعدات AUR ‏(yay/paru)",
            "AUR helper cache (yay/paru)",
            "ملفات بناء وحزم مُنزّلة من AUR؛ حذفها آمن وسيُعاد تنزيل ما يلزم عند التثبيت.",
            "Build files and downloaded AUR packages; safe to delete, re-downloaded when needed.",
            aur_items,
            "user",
            "",
            true,
            false,
        ));
    }

    // Largest ~/.cache subdirectories (excluding ones already listed)
    let mut cache_items: Vec<CleanItem> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&cache) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if ["thumbnails", "yay", "paru"].contains(&name.as_str()) {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                cache_items.push(item(
                    &format!("cache:{}", name),
                    &name,
                    &path,
                    &format!("~/.cache/{}", name),
                ));
            }
        }
    }
    cache_items.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    cache_items.truncate(15);
    cache_items.retain(|i| i.bytes > 0);
    if !cache_items.is_empty() {
        cats.push(category(
            "user-cache",
            "أكبر مجلدات كاش المستخدم",
            "Largest user cache folders",
            "اختر ما تريد حذفه من ~/.cache. التطبيقات تعيد إنشاء الكاش؛ قد تفقد جلسات أو تنزيلات مؤقتة داخل بعضها.",
            "Pick folders under ~/.cache to delete. Apps recreate cache; some may hold sessions or temporary downloads.",
            cache_items,
            "user",
            "",
            false,
            true,
        ));
    }

    // pacman package cache
    let pkg_cache = Path::new("/var/cache/pacman/pkg");
    let (total, reclaimable, count) = pacman_cache_reclaimable(pkg_cache);
    let paccache = util::tool_path("paccache");
    let mut cat = category(
        "pacman-cache",
        "كاش حزم pacman",
        "pacman package cache",
        "نسخ قديمة من الحزم المُنزّلة. نحتفظ بأحدث نسخة من كل حزمة حتى يبقى الرجوع لإصدار سابق ممكنًا.",
        "Old downloaded package versions. The newest version of each package is kept so downgrades stay possible.",
        vec![CleanItem {
            id: "pacman-cache".into(),
            label: "pacman cache".into(),
            path: pkg_cache.to_string_lossy().to_string(),
            bytes: reclaimable,
            files: count,
            detail: format!("total {}", total),
        }],
        "pkexec",
        "pkexec paccache -rk1",
        true,
        false,
    );
    if paccache.is_none() {
        cat.action = "unavailable".into();
        cat.unavailable_reason_ar =
            "أداة paccache غير مثبتة. ثبّتها بحزمة pacman-contrib لتفعيل هذا التنظيف.".to_string();
        cat.unavailable_reason_en =
            "paccache is not installed. Install the pacman-contrib package to enable this."
                .to_string();
    }
    cats.push(cat);

    // systemd journal
    let journal_bytes = journal_usage_bytes();
    let keep: u64 = 200 * 1024 * 1024;
    cats.push(category(
        "journal",
        "سجلات systemd ‏(journal)",
        "systemd journal logs",
        "تقليص السجلات إلى 200 ميجا تقريبًا مع الاحتفاظ بالأحدث.",
        "Vacuum logs down to about 200 MB, keeping the newest entries.",
        vec![CleanItem {
            id: "journal".into(),
            label: "journal".into(),
            path: "/var/log/journal".into(),
            bytes: journal_bytes.saturating_sub(keep),
            files: 0,
            detail: format!("total {}", journal_bytes),
        }],
        "pkexec",
        "pkexec journalctl --vacuum-size=200M",
        true,
        false,
    ));

    // coredumps
    let coredump = Path::new("/var/lib/systemd/coredump");
    cats.push(category(
        "coredumps",
        "تفريغات الأعطال ‏(coredumps)",
        "Crash coredumps",
        "لقطات ذاكرة من برامج انهارت؛ لا تحتاجها إلا لتحليل عطل بعينه.",
        "Memory snapshots from crashed programs; only needed to debug a specific crash.",
        vec![item(
            "coredumps",
            "coredump",
            coredump,
            "/var/lib/systemd/coredump",
        )],
        "pkexec",
        "pkexec find /var/lib/systemd/coredump -type f -delete",
        true,
        false,
    ));

    // Orphan packages
    if packages::pacman_available() {
        let orphans = packages::orphan_names();
        let all = packages::all_pacman_packages();
        let items: Vec<CleanItem> = orphans
            .iter()
            .map(|name| {
                let size = all
                    .iter()
                    .find(|p| &p.name == name)
                    .map(|p| p.size_bytes)
                    .unwrap_or(0);
                CleanItem {
                    id: format!("orphan:{}", name),
                    label: name.clone(),
                    path: String::new(),
                    bytes: size,
                    files: 0,
                    detail: "orphan dependency".into(),
                }
            })
            .collect();
        cats.push(category(
            "orphans",
            "حزم يتيمة ‏(orphans)",
            "Orphan packages",
            "تبعيات ثُبّتت لبرامج أخرى ولم يعد أي برنامج يحتاجها. راجع القائمة قبل الإزالة.",
            "Dependencies installed for other programs that nothing needs anymore. Review the list before removing.",
            items,
            "pkexec",
            "pkexec pacman -Rns --noconfirm <orphans>",
            false,
            true,
        ));
    }

    // Unused Flatpak runtimes
    if packages::flatpak_available() {
        let unused = unused_flatpak_runtimes();
        let items: Vec<CleanItem> = unused
            .iter()
            .map(|(id, size)| CleanItem {
                id: format!("flatpak-runtime:{}", id),
                label: id.clone(),
                path: String::new(),
                bytes: *size,
                files: 0,
                detail: "unused runtime".into(),
            })
            .collect();
        cats.push(category(
            "flatpak-unused",
            "بيئات Flatpak غير المستخدمة",
            "Unused Flatpak runtimes",
            "Runtimes لا يستخدمها أي تطبيق Flatpak مثبت حاليًا.",
            "Runtimes no installed Flatpak app currently uses.",
            items,
            "command",
            "flatpak uninstall --unused -y",
            true,
            false,
        ));
    }

    let _ = home;
    cats
}

/// Installed runtimes minus runtimes referenced by installed apps.
pub fn unused_flatpak_runtimes() -> Vec<(String, u64)> {
    let mut used: Vec<String> = Vec::new();
    if let Ok(out) = util::run_tool("flatpak", &["list", "--app", "--columns=runtime"]) {
        for line in out.stdout.lines() {
            let r = line.trim();
            if !r.is_empty() {
                used.push(r.to_string());
            }
        }
    }
    let mut unused = Vec::new();
    if let Ok(out) = util::run_tool(
        "flatpak",
        &["list", "--runtime", "--columns=application,branch,size"],
    ) {
        for line in out.stdout.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 3 {
                continue;
            }
            let app = cols[0].trim();
            let branch = cols[1].trim();
            let size = util::parse_size(cols[2].trim());
            let referenced = used
                .iter()
                .any(|u| u.starts_with(app) && (branch.is_empty() || u.contains(branch)));
            if !referenced {
                unused.push((format!("{}//{}", app, branch), size));
            }
        }
    }
    unused
}

fn result_ok(ar: String, en: String, freed: u64, output: String) -> ActionResult {
    ActionResult {
        ok: true,
        message_ar: ar,
        message_en: en,
        freed_bytes: freed,
        output,
    }
}

fn result_err(ar: String, en: String, output: String) -> ActionResult {
    ActionResult {
        ok: false,
        message_ar: ar,
        message_en: en,
        freed_bytes: 0,
        output,
    }
}

/// Execute one category. `selected_item_ids` restricts user-cache/orphans;
/// empty means "everything in the category" for fixed categories.
pub fn execute_clean(category_id: &str, selected_item_ids: &[String]) -> ActionResult {
    let cats = scan_clean();
    let cat = match cats.iter().find(|c| c.id == category_id) {
        Some(c) => c.clone(),
        None => {
            return result_err(
                "فئة غير معروفة".into(),
                "Unknown category".into(),
                String::new(),
            )
        }
    };
    if cat.action == "unavailable" {
        return result_err(
            cat.unavailable_reason_ar.clone(),
            cat.unavailable_reason_en.clone(),
            String::new(),
        );
    }

    let outcome = match category_id {
        "trash" => {
            let trash = util::trash_dir();
            let mut freed = 0u64;
            for sub in ["files", "info"] {
                match safety::empty_directory(&trash.join(sub)) {
                    Ok(b) => freed = freed.saturating_add(b),
                    Err(e) => return result_err(e.clone(), e, String::new()),
                }
            }
            Ok((freed, String::new()))
        }
        "thumbnails" | "aur-cache" | "user-cache" => {
            let mut freed = 0u64;
            let mut errors: Vec<String> = Vec::new();
            for it in &cat.items {
                if category_id == "user-cache"
                    && !selected_item_ids.is_empty()
                    && !selected_item_ids.contains(&it.id)
                {
                    continue;
                }
                if category_id == "aur-cache"
                    && !selected_item_ids.is_empty()
                    && !selected_item_ids.contains(&it.id)
                {
                    continue;
                }
                match safety::delete_user_path(Path::new(&it.path)) {
                    Ok(b) => freed = freed.saturating_add(b),
                    Err(e) => errors.push(e),
                }
            }
            if freed == 0 && !errors.is_empty() {
                Err(errors.join("\n"))
            } else {
                Ok((freed, errors.join("\n")))
            }
        }
        "pacman-cache" => run_pkexec(&["paccache", "-rk1"], cat.bytes),
        "journal" => run_pkexec(&["journalctl", "--vacuum-size=200M"], cat.bytes),
        "coredumps" => run_pkexec(
            &["find", "/var/lib/systemd/coredump", "-type", "f", "-delete"],
            cat.bytes,
        ),
        "orphans" => {
            let names: Vec<String> = cat
                .items
                .iter()
                .filter(|i| selected_item_ids.is_empty() || selected_item_ids.contains(&i.id))
                .map(|i| i.label.clone())
                .collect();
            if names.is_empty() {
                return result_err(
                    "لم تُختر أي حزمة يتيمة".into(),
                    "No orphan packages selected".into(),
                    String::new(),
                );
            }
            // Re-verify each name is still an orphan and not protected.
            let current = packages::orphan_names();
            let all = packages::all_pacman_packages();
            for name in &names {
                if !current.contains(name) {
                    return result_err(
                        format!("الحزمة {} لم تعد يتيمة؛ أعد الفحص", name),
                        format!("{} is no longer an orphan; rescan", name),
                        String::new(),
                    );
                }
                let groups = all
                    .iter()
                    .find(|p| &p.name == name)
                    .map(|p| p.groups.clone())
                    .unwrap_or_default();
                if let Some((ar, en)) = packages::protection_reason(name, &groups) {
                    return result_err(ar, en, String::new());
                }
            }
            let mut args: Vec<&str> = vec!["pacman", "-Rns", "--noconfirm"];
            args.extend(names.iter().map(|s| s.as_str()));
            run_pkexec(&args, cat.bytes)
        }
        "flatpak-unused" => match util::run_tool("flatpak", &["uninstall", "--unused", "-y"]) {
            Ok(out) if out.success => Ok((cat.bytes, out.stdout)),
            Ok(out) => Err(if out.stderr.is_empty() {
                out.stdout
            } else {
                out.stderr
            }),
            Err(e) => Err(e),
        },
        _ => Err("unknown category".to_string()),
    };

    match outcome {
        Ok((freed, output)) => {
            util::log_operation("clean", category_id, &format!("freed ~{} bytes", freed));
            result_ok(
                format!("اكتمل تنظيف: {}", cat.title_ar),
                format!("Cleaned: {}", cat.title_en),
                freed,
                output,
            )
        }
        Err(e) => {
            util::log_operation("clean-failed", category_id, e.trim());
            result_err(
                "فشل التنظيف أو أُلغي طلب كلمة المرور".into(),
                "Cleaning failed or the password prompt was cancelled".into(),
                e,
            )
        }
    }
}

fn run_pkexec(args: &[&str], estimated_freed: u64) -> Result<(u64, String), String> {
    match util::run_tool("pkexec", args) {
        Ok(out) if out.success => Ok((estimated_freed, out.stdout)),
        Ok(out) => Err(if out.stderr.trim().is_empty() {
            out.stdout
        } else {
            out.stderr
        }),
        Err(e) => Err(e),
    }
}

pub fn cleanable_total(cats: &[CleanCategory]) -> u64 {
    cats.iter()
        .filter(|c| c.action != "unavailable")
        .map(|c| c.bytes)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_filename_parsing() {
        assert_eq!(
            package_name_from_cache_file("firefox-128.0.3-1-x86_64.pkg.tar.zst").unwrap(),
            "firefox"
        );
        assert_eq!(
            package_name_from_cache_file("linux-cachyos-6.12.1-1-x86_64.pkg.tar.zst").unwrap(),
            "linux-cachyos"
        );
        assert_eq!(
            package_name_from_cache_file("lib32-glibc-2.40-1-x86_64.pkg.tar.zst").unwrap(),
            "lib32-glibc"
        );
        assert!(package_name_from_cache_file("random.txt").is_none());
    }

    #[test]
    fn reclaimable_keeps_newest() {
        let dir = std::env::temp_dir().join(format!("arch-sweep-pkgcache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("foo-1.0-1-x86_64.pkg.tar.zst"), vec![0u8; 100]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(dir.join("foo-2.0-1-x86_64.pkg.tar.zst"), vec![0u8; 150]).unwrap();
        std::fs::write(dir.join("bar-1.0-1-any.pkg.tar.zst"), vec![0u8; 50]).unwrap();
        let (total, reclaimable, count) = pacman_cache_reclaimable(&dir);
        assert_eq!(total, 300);
        assert_eq!(count, 3);
        assert_eq!(reclaimable, 100);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
