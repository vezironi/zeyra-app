//! Arayüz kabuğunun kullandığı durum: tek motor, ayarlar ve o anki tarama.
use crate::engine::{CleanReport, CollisionChoice, Engine, PurgeReport, RestoreResult};
use crate::error::CoreError;
use crate::history::{History, Operation, RecordState};
use crate::model::{Category, ItemId, OpId, ScanId, ScanItem};
use crate::rules;
use crate::safety::SafetyPolicy;
use crate::scan::{run_scan, CancelToken, KnownDirs, ScanContext, ScanEvent};
use crate::settings::{set_aside, Settings};
use crate::trash::TrashBackend;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;
use ts_rs::TS;

/// Hariç tutulan klasörlerden güvenlik politikası üretir.
pub type PolicyBuilder = Box<dyn Fn(Vec<PathBuf>) -> SafetyPolicy + Send + Sync>;

const HISTORY_LIMIT: u32 = 200;

pub struct App {
    engine: Mutex<Engine>,
    startup: Mutex<Startup>,
    settings_path: PathBuf,
    policy: PolicyBuilder,
    current: Mutex<ScanTicket>,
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

/// Ev klasörünün bulunduğu disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DiskView {
    pub name: String,
    #[ts(type = "number")]
    pub total_bytes: u64,
    #[ts(type = "number")]
    pub free_bytes: u64,
}

pub fn home_disk() -> Option<DiskView> {
    let home = dunce::canonicalize(dirs::home_dir()?).ok()?;
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    let disk = disks
        .iter()
        .filter(|d| home.starts_with(d.mount_point()) && d.total_space() > 0)
        .max_by_key(|d| d.mount_point().components().count())?;
    Some(DiskView {
        name: disk.mount_point().display().to_string(),
        total_bytes: disk.total_space(),
        free_bytes: disk.available_space().min(disk.total_space()),
    })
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
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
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
            startup: Mutex::new(Startup {
                settings: loaded.settings,
                settings_were_reset: loaded.was_corrupt,
                history_was_reset,
            }),
            settings_path,
            policy,
            current: Mutex::default(),
        })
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
        lock(&self.engine).clean(scan, ids, progress)
    }

    pub fn clean_system_packages(&self, scan: &str, id: &str) -> Result<u64, CoreError> {
        lock(&self.engine).clean_system_packages(scan, id)
    }

    pub fn restore(&self, op: OpId, on_collision: CollisionChoice) -> Result<Vec<RestoreResult>, CoreError> {
        lock(&self.engine).restore(op, on_collision)
    }

    pub fn purge(&self, op: OpId) -> Result<PurgeReport, CoreError> {
        lock(&self.engine).purge(op)
    }

    pub fn list_history(&self) -> Result<Vec<OperationView>, CoreError> {
        Ok(lock(&self.engine).history().list(HISTORY_LIMIT)?.into_iter().map(Into::into).collect())
    }

    /// Yalnızca dosya yöneticisinde göstermek için.
    pub fn item_path(&self, scan: &str, id: &str) -> Option<PathBuf> {
        lock(&self.engine).item_path(scan, id)
    }
}
