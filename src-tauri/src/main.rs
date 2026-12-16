#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use tauri::Manager;
use zeyra_core::app::App;
use zeyra_core::safety::SafetyPolicy;
use zeyra_core::trash::SystemTrash;

fn main() {
    tauri::Builder::default()
        // İkinci kopya aynı geçmişe ve çöpe karışmasın; açık pencere öne gelir.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let core =
                App::open(&data, Box::new(SystemTrash::new()), Box::new(SafetyPolicy::for_current_user))?;
            app.manage(core);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::startup,
            commands::start_scan,
            commands::cancel_scan,
            commands::clean,
            commands::clean_system_packages,
            commands::restore,
            commands::purge,
            commands::list_history,
            commands::save_settings,
            commands::reveal,
        ])
        .run(tauri::generate_context!())
        .expect("Zeyra başlatılamadı");
}
