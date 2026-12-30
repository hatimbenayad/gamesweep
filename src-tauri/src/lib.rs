pub mod launchers;
pub mod models;
pub mod quarantine;
pub mod safety;
pub mod scanner;
pub mod vdf;

use models::{DetectedLauncher, ScanRequest, ScanSummary};

#[tauri::command]
fn health_check() -> &'static str {
    "ok"
}

#[tauri::command]
async fn detect_launchers() -> Result<Vec<DetectedLauncher>, String> {
    scanner::detect_launchers_command().await
}

#[tauri::command]
async fn scan_storage(request: ScanRequest) -> Result<ScanSummary, String> {
    scanner::scan_storage_command(request).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            health_check,
            detect_launchers,
            scan_storage,
            quarantine::clean_items_command,
            quarantine::list_quarantine_command,
            quarantine::restore_quarantine_item_command,
            quarantine::purge_quarantine_item_command
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
