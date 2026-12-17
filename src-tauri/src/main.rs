#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use tauri::Manager;
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_window_state::StateFlags;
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
        // Ayarlar > Hakkında: destek bağlantısı ve yayınlar sayfası (izinler capabilities'te).
        .plugin(tauri_plugin_opener::init())
        // Güncellemeler: imzalı yayınlar, `tauri.conf.json` > plugins.updater.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        // Pencerenin boyutu ve yeri kapanınca saklanır, açılınca geri gelir.
        // "Görünür" bayrağı saklanmaz: tepsiye inmiş pencere bir sonraki açılışta görünmez gelmesin.
        // Çerçeve ayarı da tauri.conf.json'dan gelir.
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(StateFlags::all() & !StateFlags::VISIBLE & !StateFlags::DECORATIONS)
                .build(),
        )
        .setup(|app| {
            let data = app.path().app_data_dir()?;
            let policy = Box::new(SafetyPolicy::for_current_user);
            match App::open(&data, Box::new(SystemTrash::new()), policy) {
                Ok(core) => {
                    app.manage(core);
                }
                Err(e) => {
                    // Sürüm derlemesinde konsol yok; yoksa uygulama sessizce kapanırdı.
                    let handle = app.handle().clone();
                    app.dialog()
                        .message(format!(
                            "Zeyra açılamadı / Zeyra could not start\n\n{e}\n{}",
                            data.display()
                        ))
                        .kind(MessageDialogKind::Error)
                        .title("Zeyra")
                        .show(move |_| handle.exit(1));
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::startup,
            commands::disks,
            commands::cached_usage,
            commands::measure_disks,
            commands::build_index,
            commands::large_files,
            commands::find_duplicates,
            commands::cancel_duplicates,
            commands::duplicates,
            commands::map_list,
            commands::map_pick,
            commands::move_warnings,
            commands::map_reveal,
            commands::start_scan,
            commands::cancel_scan,
            commands::clean,
            commands::clean_safe,
            commands::security,
            commands::open_security,
            commands::privacy_scan,
            commands::icons,
            commands::self_startup,
            commands::set_self_startup,
            commands::apps,
            commands::removal_plan,
            commands::uninstall,
            commands::still_installed,
            commands::leftovers,
            commands::health,
            commands::open_task_manager,
            commands::startup_items,
            commands::set_startup,
            commands::care_summary,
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
