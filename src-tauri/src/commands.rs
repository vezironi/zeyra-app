//! Arayüzün çağırabildiği her şey. Hiçbir komut silinecek yol almaz;
//! yalnızca tarama, öğe ve işlem kimliği alır.
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::reveal_item_in_dir;
use zeyra_core::app::{App, DiskView, OperationView, Startup};
use zeyra_core::apps::leftovers::Leftovers;
use zeyra_core::apps::linux::RemovalPlan;
use zeyra_core::apps::AppEntry;
use zeyra_core::care::CareSummary;
use zeyra_core::engine::{CleanReport, CollisionChoice, PurgeReport, RestoreResult};
use zeyra_core::files::{Duplicates, LargeFiles, MapPick, MapView, MoveWarning};
use zeyra_core::health::Health;
use zeyra_core::icons::IconKind;
use zeyra_core::index::DiskUsage;
use zeyra_core::privacy::PrivacyScan;
use zeyra_core::security::SecurityStatus;
use zeyra_core::settings::Settings;
use zeyra_core::startup::StartupItem;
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

#[derive(Clone, Serialize)]
struct Bytes {
    done: u64,
    total: u64,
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

/// Haritası olmayan diskleri gezer. Hemen döner; bitince `index://done`.
#[tauri::command(async)]
pub fn build_index(handle: AppHandle, force: bool) {
    std::thread::spawn(move || {
        handle.state::<App>().build_index(&zeyra_core::app::disks(), force, &|usage| {
            let _ = handle.emit("disks://usage", usage);
        });
        let _ = handle.emit("index://done", ());
    });
}

#[tauri::command(async)]
pub fn large_files(app: State<App>) -> LargeFiles {
    app.large_files()
}

/// Hemen döner; bitince `duplicates://done` (iptalde `false`).
#[tauri::command(async)]
pub fn find_duplicates(handle: AppHandle) {
    std::thread::spawn(move || {
        let last = std::sync::Mutex::new(std::time::Instant::now());
        let found = handle.state::<App>().find_duplicates(&|done, total| {
            // Binlerce küçük dosya arayüzü olaya boğmasın.
            let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
            if done == total || last.elapsed().as_millis() > 150 {
                *last = std::time::Instant::now();
                let _ = handle.emit("duplicates://progress", Bytes { done, total });
            }
        });
        let _ = handle.emit("duplicates://done", found.is_ok());
    });
}

#[tauri::command(async)]
pub fn cancel_duplicates(app: State<App>) {
    app.cancel_duplicates();
}

#[tauri::command(async)]
pub fn duplicates(app: State<App>) -> Duplicates {
    app.duplicates()
}

#[tauri::command(async)]
pub fn map_list(app: State<App>, mount: String, dir: u32) -> Res<MapView> {
    app.map_list(&mount, dir)
}

#[tauri::command(async)]
pub fn map_pick(app: State<App>, id: String) -> Res<MapPick> {
    app.map_pick(&id)
}

#[tauri::command(async)]
pub fn move_warnings(app: State<App>, scan_id: String, item_ids: Vec<String>) -> Vec<MoveWarning> {
    app.move_warnings(&scan_id, &item_ids)
}

#[tauri::command(async)]
pub fn map_reveal(app: State<App>, id: String) -> Res<()> {
    reveal_item_in_dir(app.map_path(&id)?).map_err(|e| CoreError::Io(e.to_string()))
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

/// Yalnızca okur; hiçbir güvenlik ayarı değiştirilmez.
#[tauri::command(async)]
pub fn security(app: State<App>) -> SecurityStatus {
    app.security()
}

#[tauri::command(async)]
pub fn open_security(app: State<App>) -> Res<()> {
    app.open_security()
}

#[tauri::command(async)]
pub fn privacy_scan(app: State<App>) -> PrivacyScan {
    app.privacy_scan()
}

/// Yol değil kimlik alır; kaynağı çekirdek kendi listesinden bulur.
#[tauri::command(async)]
pub fn icons(app: State<App>, kind: IconKind, ids: Vec<String>) -> Vec<Option<String>> {
    app.icons(kind, &ids)
}

#[tauri::command(async)]
pub fn self_startup(app: State<App>) -> bool {
    app.self_startup()
}

/// Yalnızca Zeyra'nın kendi başlangıç kaydı yazılır veya silinir.
#[tauri::command(async)]
pub fn set_self_startup(app: State<App>, on: bool) -> Res<()> {
    app.set_self_startup(on)
}

#[tauri::command(async)]
pub fn apps(app: State<App>) -> Vec<AppEntry> {
    app.apps()
}

/// Linux'ta kuru çalıştırma; hiçbir şey kaldırılmaz.
#[tauri::command(async)]
pub fn removal_plan(app: State<App>, id: String) -> Res<RemovalPlan> {
    app.removal_plan(&id)
}

/// Kaldırıcı kapanınca döner; uygulamanın gidip gitmediğini `still_installed` söyler.
#[tauri::command(async)]
pub fn uninstall(app: State<App>, id: String) -> Res<()> {
    app.uninstall(&id)
}

#[tauri::command(async)]
pub fn still_installed(app: State<App>, id: String) -> bool {
    app.still_installed(&id)
}

#[tauri::command(async)]
pub fn leftovers(app: State<App>) -> Leftovers {
    app.leftovers()
}

#[tauri::command(async)]
pub fn health(app: State<App>) -> Health {
    app.health()
}

#[tauri::command(async)]
pub fn open_task_manager(app: State<App>) -> Res<()> {
    app.open_task_manager()
}

#[tauri::command(async)]
pub fn startup_items(app: State<App>) -> Vec<StartupItem> {
    app.startup_items()
}

/// Yalnızca son listedeki öğe; değiştirmeden hemen önce yeniden okunur.
#[tauri::command(async)]
pub fn set_startup(app: State<App>, id: String, enabled: bool) -> Res<StartupItem> {
    app.set_startup(&id, enabled)
}

/// Güncel Temizlik taramasındaki bütün Güvenli öğeler; seçimi çekirdek yapar.
#[tauri::command(async)]
pub fn clean_safe(handle: AppHandle, app: State<App>, scan_id: String) -> Res<CleanReport> {
    app.clean_safe(&scan_id, &mut |done, total| {
        let _ = handle.emit("clean://progress", Progress { done, total });
    })
}

#[tauri::command(async)]
pub fn care_summary(app: State<App>) -> CareSummary {
    app.care_summary()
}

#[tauri::command(async)]
pub fn clean_system_packages(app: State<App>, scan_id: String, item_id: String) -> Res<u64> {
    app.clean_system_packages(&scan_id, &item_id)
}

#[tauri::command(async)]
pub fn restore(
    app: State<App>,
    op: i64,
    choice: CollisionChoice,
    lang: Option<String>,
) -> Res<Vec<RestoreResult>> {
    app.restore_in(op, choice, lang.as_deref().unwrap_or("tr"))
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
