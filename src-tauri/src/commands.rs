//! Arayüzün çağırabildiği her şey. Hiçbir komut silinecek yol almaz;
//! yalnızca tarama, öğe ve işlem kimliği alır.
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::reveal_item_in_dir;
use zeyra_core::app::{App, DiskView, OperationView, Startup};
use zeyra_core::engine::{CleanReport, CollisionChoice, PurgeReport, RestoreResult};
use zeyra_core::index::DiskUsage;
use zeyra_core::settings::Settings;
use zeyra_core::CoreError;

type Res<T> = Result<T, CoreError>;

#[derive(Clone, Serialize)]
#[serde(untagged)]
enum ScanDone {
    Ok {
        #[serde(rename = "scanId")]
        scan_id: String,
    },
    Err {
        error: CoreError,
    },
}

/// Arayüzün verdiği tarama numarasını sonuçla birlikte geri taşır.
#[derive(Clone, Serialize)]
struct ScanMessage {
    token: u64,
    event: zeyra_core::scan::ScanEvent,
}

#[derive(Clone, Serialize)]
struct ScanFinished {
    token: u64,
    result: ScanDone,
}

#[derive(Clone, Serialize)]
struct Progress {
    done: usize,
    total: usize,
}

#[tauri::command]
pub fn startup(app: State<App>) -> Startup {
    app.startup()
}

#[tauri::command(async)]
pub fn disks() -> Vec<DiskView> {
    zeyra_core::app::disks()
}

#[tauri::command(async)]
pub fn cached_usage(app: State<App>) -> Vec<DiskUsage> {
    app.cached_usage()
}

/// Hemen döner; ara ve son sonuçlar `disks://usage` ile gelir.
#[tauri::command(async)]
pub fn measure_disks(handle: AppHandle, force: bool) {
    std::thread::spawn(move || {
        handle.state::<App>().measure_disks(&zeyra_core::app::disks(), force, &|usage| {
            let _ = handle.emit("disks://usage", usage);
        });
    });
}

/// Hemen döner; sonuçlar `scan://event` ve `scan://done` ile gelir.
#[tauri::command(async)]
pub fn start_scan(handle: AppHandle, token: u64) {
    let ticket = handle.state::<App>().begin_scan();
    std::thread::spawn(move || {
        let emit = |event| {
            let _ = handle.emit("scan://event", ScanMessage { token, event });
        };
        let result = match handle.state::<App>().scan(&ticket, &emit) {
            Ok(scan_id) => ScanDone::Ok { scan_id },
            Err(error) => ScanDone::Err { error },
        };
        let _ = handle.emit("scan://done", ScanFinished { token, result });
    });
}

#[tauri::command(async)]
pub fn cancel_scan(app: State<App>) {
    app.cancel_scan();
}

#[tauri::command(async)]
pub fn clean(handle: AppHandle, app: State<App>, scan_id: String, item_ids: Vec<String>) -> Res<CleanReport> {
    app.clean(&scan_id, &item_ids, &mut |done, total| {
        let _ = handle.emit("clean://progress", Progress { done, total });
    })
}

#[tauri::command(async)]
pub fn clean_system_packages(app: State<App>, scan_id: String, item_id: String) -> Res<u64> {
    app.clean_system_packages(&scan_id, &item_id)
}

#[tauri::command(async)]
pub fn restore(app: State<App>, op: i64, choice: CollisionChoice) -> Res<Vec<RestoreResult>> {
    app.restore(op, choice)
}

#[tauri::command(async)]
pub fn purge(app: State<App>, op: i64) -> Res<PurgeReport> {
    app.purge(op)
}

#[tauri::command(async)]
pub fn list_history(app: State<App>) -> Res<Vec<OperationView>> {
    app.list_history()
}

#[tauri::command(async)]
pub fn save_settings(app: State<App>, settings: Settings) -> Res<()> {
    app.save_settings(settings)
}

/// Öğeyi dosya yöneticisinde gösterir.
#[tauri::command(async)]
pub fn reveal(app: State<App>, scan_id: String, item_id: String) -> Res<()> {
    let path = app.item_path(&scan_id, &item_id).ok_or(CoreError::ScanExpired)?;
    reveal_item_in_dir(path).map_err(|e| CoreError::Io(e.to_string()))
}
