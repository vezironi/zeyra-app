//! Arayüz kabuğunun kullandığı durum: tek motor, ayarlar ve o anki tarama.
use crate::engine::{CleanReport, CollisionChoice, Engine, ProcessProbe, PurgeReport, RestoreResult};
use crate::error::CoreError;
use crate::files::FileTools;
use crate::history::{now, History, Operation, RecordState};
use crate::index::{complete, index_disk, DiskUsage};
use crate::model::{Category, ItemId, OpId, ScanId, ScanItem};
use crate::platform;
use crate::rules;
use crate::safety::SafetyPolicy;
use crate::scan::{run_scan, CancelToken, KnownDirs, ScanContext, ScanEvent};
use crate::settings::{set_aside, Settings};
use crate::startup::{StartupBackend, StartupItem};
use crate::trash::TrashBackend;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;
use ts_rs::TS;

/// Hariç tutulan klasörlerden güvenlik politikası üretir.
pub type PolicyBuilder = Box<dyn Fn(Vec<PathBuf>) -> SafetyPolicy + Send + Sync>;

const HISTORY_LIMIT: u32 = 200;
/// Saklanan disk ölçümünün geçerlilik süresi (saniye).
const USAGE_MAX_AGE: i64 = 24 * 3600;

pub struct App {
    pub(crate) engine: Mutex<Engine>,
    pub(crate) files: FileTools,
    startup: Mutex<Startup>,
    settings_path: PathBuf,
    policy: PolicyBuilder,
    current: Mutex<ScanTicket>,
    usage_path: PathBuf,
    /// Aynı anda tek disk gezisi.
    pub(crate) measuring: Mutex<()>,
    /// Bilgisayar Sağlığı'nın son örneği; işlemci oranı bir öncekine göre hesaplanır.
    pub(crate) system: Mutex<Option<sysinfo::System>>,
    pub(crate) startup_items: Box<dyn StartupBackend>,
    /// Arayüze verilen son başlangıç listesi; değiştirme yalnızca bundaki öğelere yapılır.
    pub(crate) startup_listing: Mutex<Vec<StartupItem>>,
    pub(crate) app_sources: Vec<Box<dyn crate::apps::AppSource>>,
    /// Arayüze verilen son uygulama listesi; kaldırma yalnızca bundakilere yapılır.
    pub(crate) app_listing: Mutex<Vec<(usize, crate::apps::AppRecord)>>,
    /// Kaldırıcısı başlatılmış ve gidip gitmediği henüz anlaşılmamış uygulamalar (kaynak numarasıyla).
    pub(crate) pending_uninstalls: Mutex<Vec<(usize, crate::apps::AppRecord)>>,
    /// Kaldırıcısı şu an açık olan uygulamanın adı; ikinci bir kaldırıcı aynı anda açılmaz.
    pub(crate) uninstalling: Mutex<Option<String>>,
    pub(crate) launcher: Box<dyn crate::apps::uninstall::Launcher>,
    pub(crate) runner: Box<dyn crate::apps::linux::Runner>,
    pub(crate) removed_path: PathBuf,
    pub(crate) leftover_dirs: crate::apps::leftovers::LeftoverDirs,
    pub(crate) privacy_dirs: crate::privacy::PrivacyDirs,
    /// Çizilmiş simgeler; okunamayan kaynak da `None` olarak saklanır.
    pub(crate) icon_cache: Mutex<std::collections::HashMap<crate::icons::IconSource, Option<String>>>,
    /// Bilgisayar Sağlığı'ndaki program adı ve programın dosyası.
    pub(crate) process_icons: Mutex<std::collections::HashMap<String, crate::icons::IconSource>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Startup {
    pub settings: Settings,
    /// Ayar dosyası bozuktu; hariç tutulan klasörler de sıfırlandı.
    pub settings_were_reset: bool,
    /// Geçmiş dosyası bozuktu; eski işlemler buradan geri alınamaz.
    pub history_was_reset: bool,
}

/// Bilgisayara bağlı bir disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DiskView {
    /// Windows: `C:\`; Linux: bağlama noktası.
    pub mount: String,
    /// Kullanıcının verdiği ad; yoksa boş.
    pub label: String,
    #[ts(type = "number")]
    pub total_bytes: u64,
    #[ts(type = "number")]
    pub free_bytes: u64,
}

/// Bütün diskler; ev klasörünün bulunduğu disk başta.
pub fn disks() -> Vec<DiskView> {
    let Ok(list) = sysinfo::Disks::new_with_refreshed_list() else { return vec![] };
    let home = dirs::home_dir().and_then(|h| dunce::canonicalize(h).ok()).unwrap_or_default();
    let mut found: Vec<(usize, DiskView)> = list
        .iter()
        .filter(|d| d.total_space() > 0 && is_user_disk(d.mount_point(), d.file_system(), d.is_read_only()))
        .map(|d| {
            let mount = d.mount_point();
            let holds_home = if home.starts_with(mount) { mount.components().count() } else { 0 };
            let view = DiskView {
                mount: mount.display().to_string(),
                // Linux burada aygıt yolunu verir; kullanıcıya bir şey anlatmaz.
                label: if cfg!(windows) { d.name().to_string_lossy().into_owned() } else { String::new() },
                total_bytes: d.total_space(),
                free_bytes: d.available_space().min(d.total_space()),
            };
            (holds_home, view)
        })
        .collect();
    // En özgül bağlama noktası kazanır: `/home` ayrıysa `/` değil.
    let best = found.iter().map(|f| f.0).max().unwrap_or(0);
    found.sort_by(|a, b| (a.0 != best, &a.1.mount).cmp(&(b.0 != best, &b.1.mount)));
    // Aynı disk iki yere bağlı olabilir; iki kez okunursa her dosyanın "kopyası" görünür.
    let mut seen = std::collections::HashSet::new();
    found
        .into_iter()
        .map(|f| f.1)
        .filter(|d| {
            let id = platform::volume_id(Path::new(&d.mount)).unwrap_or_else(|| d.mount.clone());
            seen.insert(id)
        })
        .collect()
}

/// Açılış bölümü, Snap paketi veya bellekte duran dosya sistemi değil mi?
/// Salt okunur bağlamalar (WSL çekirdek başlıkları, CD/DVD) da dışarıda: temizlenemez, doluluk uyarısı anlamsızdır.
fn is_user_disk(mount: &Path, file_system: &std::ffi::OsStr, read_only: bool) -> bool {
    let virtual_fs =
        ["squashfs", "tmpfs", "overlay", "efivarfs", "nfs", "nfs4", "cifs", "smb3", "9p", "davfs"];
    // rclone gibi bulut bağlantıları; okumak dosyaları indirirdi. NTFS `fuseblk` olarak görünür.
    let remote = file_system.to_string_lossy().starts_with("fuse.");
    !read_only
        && (cfg!(windows)
            || !(remote
                || virtual_fs.iter().any(|f| file_system == *f)
                || ["/boot", "/snap", "/var/lib", "/run/snapd"].iter().any(|p| mount.starts_with(p))))
}

/// Süren bir taramanın bileti; yenisi başlayınca iptal olur.
#[derive(Debug, Clone, Default)]
pub struct ScanTicket {
    generation: u64,
    pub cancel: CancelToken,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RecordView {
    #[ts(type = "number")]
    pub id: i64,
    pub display_path: String,
    #[ts(type = "number")]
    pub bytes: u64,
    pub category: Category,
    pub state: RecordState,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OperationView {
    #[ts(type = "number")]
    pub id: OpId,
    /// Unix saniyesi.
    #[ts(type = "number")]
    pub started_at: i64,
    pub records: Vec<RecordView>,
}

impl From<Operation> for OperationView {
    fn from(o: Operation) -> Self {
        let view = |r: crate::history::Record| RecordView {
            id: r.id,
            display_path: r.path.display().to_string(),
            bytes: r.bytes,
            category: r.category,
            state: r.state,
            reason: r.reason,
        };
        Self { id: o.id, started_at: o.started_at, records: o.records.into_iter().map(view).collect() }
    }
}

/// Bir komutun paniği sonrakileri kilitlemesin; motor her çağrıda tutarlı durumdadır.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl App {
    pub fn open(
        data_dir: &Path,
        trash: Box<dyn TrashBackend>,
        policy: PolicyBuilder,
    ) -> Result<Self, CoreError> {
        std::fs::create_dir_all(data_dir)?;
        let settings_path = data_dir.join("settings.json");
        let loaded = Settings::load(&settings_path);
        let (history, history_was_reset) = History::open_or_reset(&data_dir.join("history.db"))?;
        let mut engine = Engine::new(policy(loaded.settings.excluded.clone()), trash, history);
        // Çöp şu an okunamıyorsa kayıtlar bekler; sonraki açılışta yeniden denenir.
        let _ = engine.recover_pending();
        Ok(Self {
            engine: Mutex::new(engine),
            files: FileTools::default(),
            startup: Mutex::new(Startup {
                settings: loaded.settings,
                settings_were_reset: loaded.was_corrupt,
                history_was_reset,
            }),
            settings_path,
            policy,
            current: Mutex::default(),
            usage_path: data_dir.join("disks.json"),
            measuring: Mutex::default(),
            system: Mutex::default(),
            startup_items: crate::startup::default_backend(),
            startup_listing: Mutex::default(),
            app_sources: crate::apps::default_sources(),
            app_listing: Mutex::default(),
            pending_uninstalls: Mutex::default(),
            uninstalling: Mutex::default(),
            launcher: Box::new(crate::apps::uninstall::SystemLauncher),
            runner: Box::new(crate::apps::linux::SystemRunner),
            removed_path: data_dir.join("removed-apps.json"),
            leftover_dirs: crate::apps::leftovers::LeftoverDirs::current(),
            privacy_dirs: crate::privacy::PrivacyDirs::current(),
            icon_cache: Mutex::default(),
            process_icons: Mutex::default(),
        })
    }

    /// Testler için: çalışan programları başka kaynaktan okur.
    pub fn with_process_probe(self, probe: ProcessProbe) -> Self {
        let engine = self.engine.into_inner().unwrap_or_else(|e| e.into_inner());
        Self { engine: Mutex::new(engine.with_process_probe(probe)), ..self }
    }

    pub fn startup(&self) -> Startup {
        lock(&self.startup).clone()
    }

    pub fn save_settings(&self, settings: Settings) -> Result<(), CoreError> {
        // Okunamamış eski ayarların üzerine yazma; kullanıcı kurtarmak isteyebilir.
        if self.startup().settings_were_reset && self.settings_path.symlink_metadata().is_ok() {
            set_aside(&self.settings_path)?;
        }
        settings.save(&self.settings_path)?;
        lock(&self.engine).set_policy((self.policy)(settings.excluded.clone()));
        let mut startup = lock(&self.startup);
        startup.settings = settings;
        startup.settings_were_reset = false;
        Ok(())
    }

    /// Önceki taramayı iptal eder ve sonucunu geçersiz kılar.
    pub fn begin_scan(&self) -> ScanTicket {
        let mut current = lock(&self.current);
        current.cancel.cancel();
        *current = ScanTicket { generation: current.generation + 1, cancel: CancelToken::new() };
        lock(&self.engine).register_scan(vec![]);
        current.clone()
    }

    /// Daha yeni bir tarama başladıysa `None`.
    pub fn finish_scan(&self, ticket: &ScanTicket, items: Vec<ScanItem>) -> Option<ScanId> {
        let current = lock(&self.current);
        (current.generation == ticket.generation && !ticket.cancel.is_cancelled())
            .then(|| lock(&self.engine).register_scan(items))
    }

    pub fn cancel_scan(&self) {
        lock(&self.current).cancel.cancel();
    }

    /// Bileti alınmış taramayı sonuna kadar çalıştırır.
    pub fn scan(&self, ticket: &ScanTicket, emit: &(dyn Fn(ScanEvent) + Sync)) -> Result<ScanId, CoreError> {
        let settings = self.startup().settings;
        let cx = ScanContext {
            dirs: KnownDirs::current().ok_or_else(|| CoreError::Io("home folder not found".into()))?,
            policy: (self.policy)(settings.excluded.clone()),
            settings,
            cancel: ticket.cancel.clone(),
            now: SystemTime::now(),
            running: rules::running_processes(),
        };
        let items = run_scan(&rules::default_rules(), &cx, emit)?;
        self.finish_scan(ticket, items).ok_or(CoreError::Cancelled)
    }

    pub fn clean(
        &self,
        scan: &str,
        ids: &[ItemId],
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<CleanReport, CoreError> {
        let report = lock(&self.engine).clean(scan, ids, progress)?;
        self.forget_moved(&report);
        Ok(report)
    }

    pub fn clean_system_packages(&self, scan: &str, id: &str) -> Result<u64, CoreError> {
        lock(&self.engine).clean_system_packages(scan, id)
    }

    pub fn restore(&self, op: OpId, on_collision: CollisionChoice) -> Result<Vec<RestoreResult>, CoreError> {
        self.restore_in(op, on_collision, "tr")
    }

    /// `lang`: arayüz dili; kopya olarak geri alınan dosyanın adındaki söz bu dilde yazılır.
    pub fn restore_in(
        &self,
        op: OpId,
        on_collision: CollisionChoice,
        lang: &str,
    ) -> Result<Vec<RestoreResult>, CoreError> {
        let mut engine = lock(&self.engine);
        engine.set_copy_label(if lang == "en" { "restored" } else { crate::trash::DEFAULT_COPY_LABEL });
        let results = engine.restore(op, on_collision)?;
        drop(engine);
        self.remember_restored(&results);
        Ok(results)
    }

    pub fn purge(&self, op: OpId) -> Result<PurgeReport, CoreError> {
        lock(&self.engine).purge(op)
    }

    pub fn list_history(&self) -> Result<Vec<OperationView>, CoreError> {
        Ok(lock(&self.engine).history().list(HISTORY_LIMIT)?.into_iter().map(Into::into).collect())
    }

    /// Son ölçümler; hiç ölçülmediyse veya dosya okunamıyorsa boş.
    pub fn cached_usage(&self) -> Vec<DiskUsage> {
        std::fs::read(&self.usage_path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    /// Diskleri sırayla ölçer ve sonucu saklar. Bir günden yeni ölçüm, `force` değilse yinelenmez.
    /// Zaten süren bir ölçüm varsa ikincisi başlamaz.
    pub fn measure_disks(&self, disks: &[DiskView], force: bool, emit: &(dyn Fn(DiskUsage) + Sync)) {
        let Ok(_running) = self.measuring.try_lock() else { return };
        let stale = |d: &DiskView, saved: &[DiskUsage]| {
            let fresh = |u: &DiskUsage| u.mount == d.mount && now() - u.measured_at < USAGE_MAX_AGE;
            force || !saved.iter().any(fresh)
        };
        self.walk_disks(disks, &stale, emit);
    }

    pub(crate) fn current_policy(&self) -> SafetyPolicy {
        (self.policy)(self.startup().settings.excluded)
    }

    /// İstenen diskleri gezer; dizini bellekte, tür dökümünü diskte saklar.
    pub(crate) fn walk_disks(
        &self,
        disks: &[DiskView],
        wanted: &dyn Fn(&DiskView, &[DiskUsage]) -> bool,
        emit: &(dyn Fn(DiskUsage) + Sync),
    ) {
        let home = dirs::home_dir().and_then(|h| dunce::canonicalize(h).ok()).unwrap_or_default();
        let mut saved = self.cached_usage();
        for disk in disks {
            if !wanted(disk, &saved) {
                continue;
            }
            let usage = |parts, files, finished| DiskUsage {
                mount: disk.mount.clone(),
                parts,
                finished,
                measured_at: if finished { now() } else { 0 },
                files,
            };
            let partial = |parts, files| emit(usage(parts, files, false));
            let Some(mut index) = index_disk(Path::new(&disk.mount), &home, &CancelToken::new(), &partial)
            else {
                continue;
            };
            let parts = complete(std::mem::take(&mut index.parts), disk.total_bytes - disk.free_bytes);
            let result = usage(parts, index.files_read, true);
            saved.retain(|u| u.mount != disk.mount);
            saved.push(result.clone());
            self.store_index(&disk.mount, index);
            emit(result);
            // Saklanamazsa yalnızca sonraki açılışta yeniden ölçülür.
            if let Ok(json) = serde_json::to_vec(&saved) {
                let _ = std::fs::write(&self.usage_path, json);
            }
        }
    }

    /// Yalnızca dosya yöneticisinde göstermek için.
    pub fn item_path(&self, scan: &str, id: &str) -> Option<PathBuf> {
        lock(&self.engine).item_path(scan, id)
    }
}

#[cfg(test)]
mod disk_filter {
    use super::is_user_disk;
    use std::ffi::OsStr;
    use std::path::Path;

    #[test]
    fn read_only_mounts_are_not_user_disks() {
        // WSL'nin çekirdek başlıkları ya da bir CD/DVD: temizlenemez, doluluk uyarısı anlamsız.
        assert!(!is_user_disk(Path::new("/usr/src/linux-headers"), OsStr::new("ext4"), true));
        assert!(!is_user_disk(Path::new(r"E:\"), OsStr::new("UDF"), true));
        assert!(is_user_disk(Path::new("/"), OsStr::new("ext4"), false));
        assert!(is_user_disk(Path::new(r"C:\"), OsStr::new("NTFS"), false));
    }
}
