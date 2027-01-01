pub mod clean;
pub mod files;
pub mod hash;
pub mod model;
pub mod packages;
pub mod safety;
pub mod sys;
pub mod util;

use model::{ActionResult, CleanCategory, Dashboard, FilesScan, Program, UninstallPreview};
use std::path::Path;

#[tauri::command]
async fn get_dashboard() -> Dashboard {
    tauri::async_runtime::spawn_blocking(sys::dashboard)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn scan_clean() -> Vec<CleanCategory> {
    tauri::async_runtime::spawn_blocking(clean::scan_clean)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn execute_clean(category_id: String, selected_item_ids: Vec<String>) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        clean::execute_clean(&category_id, &selected_item_ids)
    })
    .await
    .unwrap_or_else(|e| ActionResult {
        ok: false,
        message_ar: format!("خطأ داخلي: {}", e),
        message_en: format!("Internal error: {}", e),
        freed_bytes: 0,
        output: String::new(),
    })
}

#[tauri::command]
async fn list_programs() -> Vec<Program> {
    tauri::async_runtime::spawn_blocking(packages::list_programs)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn preview_uninstall(id: String) -> Result<UninstallPreview, String> {
    tauri::async_runtime::spawn_blocking(move || packages::preview_uninstall(&id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn uninstall_program(id: String) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || packages::uninstall(&id))
        .await
        .unwrap_or_else(|e| ActionResult {
            ok: false,
            message_ar: format!("خطأ داخلي: {}", e),
            message_en: format!("Internal error: {}", e),
            freed_bytes: 0,
            output: String::new(),
        })
}

#[tauri::command]
async fn scan_files() -> FilesScan {
    tauri::async_runtime::spawn_blocking(files::scan_files)
        .await
        .unwrap_or_default()
}

#[tauri::command]
async fn trash_files(paths: Vec<String>) -> ActionResult {
    tauri::async_runtime::spawn_blocking(move || {
        let mut moved = 0u64;
        let mut freed = 0u64;
        let mut errors: Vec<String> = Vec::new();
        for p in &paths {
            let path = Path::new(p);
            let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            match safety::move_to_trash(path) {
                Ok(()) => {
                    moved += 1;
                    freed = freed.saturating_add(size);
                }
                Err(e) => errors.push(e),
            }
        }
        util::log_operation(
            "trash-files",
            &format!("{} file(s)", moved),
            &format!("{} bytes, {} error(s)", freed, errors.len()),
        );
        ActionResult {
            ok: errors.is_empty(),
            message_ar: format!("نُقل {} ملف إلى سلة المهملات", moved),
            message_en: format!("Moved {} file(s) to trash", moved),
            freed_bytes: freed,
            output: errors.join("\n"),
        }
    })
    .await
    .unwrap_or_else(|e| ActionResult {
        ok: false,
        message_ar: format!("خطأ داخلي: {}", e),
        message_en: format!("Internal error: {}", e),
        freed_bytes: 0,
        output: String::new(),
    })
}

#[tauri::command]
fn get_icon(path: String) -> Result<String, String> {
    sys::icon_data_uri(&path)
}

#[tauri::command]
fn initial_page() -> String {
    std::env::var("ARCH_SWEEP_PAGE").unwrap_or_else(|_| "dashboard".to_string())
}

/// Headless scan used by `--self-test`: prints JSON, needs no display and
/// no pacman (missing tools are reported, not fatal).
pub fn self_test_json() -> String {
    let dashboard = sys::dashboard();
    let categories = clean::scan_clean();
    let programs = packages::list_programs();
    let value = serde_json::json!({
        "app": "arch-sweep",
        "version": env!("CARGO_PKG_VERSION"),
        "dashboard": serde_json::to_value(&dashboard).unwrap_or_default(),
        "clean_categories": categories.iter().map(|c| serde_json::json!({
            "id": c.id,
            "bytes": c.bytes,
            "files": c.files,
            "action": c.action,
            "items": c.items.len(),
        })).collect::<Vec<_>>(),
        "programs": programs.iter().take(20).map(|p| serde_json::json!({
            "id": p.id,
            "name": p.name,
            "source": p.source,
            "size_bytes": p.size_bytes,
            "usage": p.usage,
            "protected": p.protected,
        })).collect::<Vec<_>>(),
        "programs_total": programs.len(),
    });
    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
}

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_dashboard,
            scan_clean,
            execute_clean,
            list_programs,
            preview_uninstall,
            uninstall_program,
            scan_files,
            trash_files,
            get_icon,
            initial_page
        ])
        .run(tauri::generate_context!())
        .expect("error while running Arch Sweep");
}
