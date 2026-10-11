mod accounts;
mod db;
mod error;
mod modules;
mod secrets;

use tauri::Manager;

#[cfg(target_os = "windows")]
use window_vibrancy::{apply_acrylic, apply_mica};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&data_dir)?;
            let db = db::Db::open(&data_dir.join("nexus-desk.db"), &modules::migrations())?;
            app.manage(db);
            app.manage(secrets::Secrets::for_app(&data_dir));
            app.manage(accounts::ConnectState::default());

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_shadow(true);

                #[cfg(target_os = "windows")]
                {
                    // Apply Mica effect on Windows 11 if possible, or fallback to Acrylic
                    if apply_mica(&window, None).is_err() {
                        let _ = apply_acrylic(&window, Some((18, 18, 18, 125)));
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            accounts::account_providers,
            accounts::account_configure_provider,
            accounts::account_list,
            accounts::account_connect,
            accounts::account_cancel_connect,
            accounts::account_remove,
            modules::calendar::calendar_list,
            modules::calendar::calendar_add,
            modules::calendar::calendar_update,
            modules::calendar::calendar_remove,
            modules::calendar::calendar_set_enabled,
            modules::calendar::calendar_refresh,
            modules::calendar::calendar_events,
            modules::memo::memo_get,
            modules::memo::memo_save,
            modules::todo::todo_list,
            modules::todo::todo_add,
            modules::todo::todo_set_completed,
            modules::todo::todo_delete,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
