//! REMAP's precision-critical spreadsheet, matching, and Tauri command core.

pub mod backup;
pub mod commands;
pub mod excel_engine;
pub mod matching;
pub mod profile;
pub mod report;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::list_sheet_names,
            commands::preview_sheet,
            commands::list_profiles,
            commands::save_profile,
            commands::delete_profile,
            commands::dry_run_match,
            commands::commit_transfer,
        ])
        .run(tauri::generate_context!())
        .expect("error while running REMAP");
}
