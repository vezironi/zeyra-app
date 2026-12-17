//! Kuralları çalıştırır ve bulunanları tek listede toplar. Diskte hiçbir şeyi değiştirmez.
use crate::error::CoreError;
use crate::model::{Category, ItemView, Safety, ScanItem};
use crate::platform;
use crate::safety::{fingerprint_until, SafetyPolicy, Tool};
use crate::settings::Settings;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::SystemTime;
use ts_rs::TS;

#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
#[ts(export)]
pub enum ScanEvent {
    CategoryStarted(Category),
    Item(ItemView),
    Unreadable(#[ts(type = "number")] u64),
    Finished {
        #[ts(type = "number")]
        total: u64,
    },
}

/// Kuralların baktığı yerler; testlerde geçici klasörü gösterir.
#[derive(Debug, Clone)]
pub struct KnownDirs {
    pub home: PathBuf,
    pub cache: PathBuf,
    /// Windows: `%LOCALAPPDATA%`.
    pub local_data: PathBuf,
    /// `None`: geçici klasör bellekte duruyor ya da güvenle tanınamadı.
    pub temp: Option<PathBuf>,
    /// `CARGO_HOME`; yoksa `~/.cargo`.
    pub cargo_home: PathBuf,
    /// `npm_config_cache` ile değiştirilmiş npm önbelleği; yalnızca içindeki `_cacache` alınır.
    pub npm_cache: Option<PathBuf>,
    /// `PIP_CACHE_DIR`; yalnızca pip'in kendi klasörlerini içeriyorsa önbellek sayılır.
    pub pip_cache: Option<PathBuf>,
}

/// Ortam değişkenindeki mutlak yol; göreli ya da boş değer yok sayılır.
fn env_dir(names: &[&str]) -> Option<PathBuf> {
    names.iter().filter_map(std::env::var_os).map(PathBuf::from).find(|p| p.is_absolute())
}

impl KnownDirs {
    pub fn current() -> Option<Self> {
        let home = dirs::home_dir()?;
        Some(Self {
            cache: dirs::cache_dir()?,
            local_data: dirs::data_local_dir()?,
            temp: platform::temp_dir(),
            cargo_home: env_dir(&["CARGO_HOME"]).unwrap_or_else(|| home.join(".cargo")),
            npm_cache: env_dir(&["npm_config_cache", "NPM_CONFIG_CACHE"]),
            pip_cache: env_dir(&["PIP_CACHE_DIR"]),
            home,
        })
    }
}

pub struct ScanContext {
    pub dirs: KnownDirs,
    pub settings: Settings,
    pub policy: SafetyPolicy,
    pub cancel: CancelToken,
    pub now: SystemTime,
    /// Çalışan programların adları.
    pub running: Vec<String>,
}

impl ScanContext {
    pub fn check_cancel(&self) -> Result<(), CoreError> {
        if self.cancel.is_cancelled() {
            Err(CoreError::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Yolu ölçüp öğeye çevirir. Korunan, okunamayan veya yer açmayan yol için `None`.
    pub fn item(
        &self,
        category: Category,
        safety: Safety,
        label: impl Into<String>,
        path: &Path,
    ) -> Result<Option<ScanItem>, CoreError> {
        self.check_cancel()?;
        if self.policy.check(path, Tool::Cleanup).is_err() {
            return Ok(None);
        }
        let fp = fingerprint_until(path, &|| self.cancel.is_cancelled());
        self.check_cancel()?;
        Ok(fp
            .ok()
            // Buluttaki dosyayı taşımak indirmeyi başlatabilir.
            .filter(|fp| fp.bytes > 0 && fp.cloud_only == 0)
            .map(|fingerprint| ScanItem {
                id: uuid::Uuid::new_v4().to_string(),
                category,
                tool: Tool::Cleanup,
                safety,
                label: label.into(),
                path: path.to_owned(),
                fingerprint,
                group: None,
                owner: None,
                blocked_by: None,
                reversible: true,
            }))
    }
}

pub trait Rule: Send + Sync {
    fn category(&self) -> Category;
    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError>;
}

/// Kuralları paralel çalıştırır; sonuçları kural sırasıyla yayınlar.
/// Bir kuralın hatası diğerlerini durdurmaz.
pub fn run_scan(
    rules: &[Box<dyn Rule>],
    cx: &ScanContext,
    emit: &(dyn Fn(ScanEvent) + Sync),
) -> Result<Vec<ScanItem>, CoreError> {
    let mut items: Vec<ScanItem> = Vec::new();
    std::thread::scope(|s| {
        let running: Vec<_> = rules
            .iter()
            .map(|rule| {
                s.spawn(move || {
                    emit(ScanEvent::CategoryStarted(rule.category()));
                    rule.scan(cx)
                })
            })
            .collect();
        for handle in running {
            let found = match handle.join() {
                Ok(Ok(found)) => found,
                _ => {
                    emit(ScanEvent::Unreadable(1));
                    continue;
                }
            };
            for item in found {
                // Aynı yer iki kez sayılmasın.
                let overlaps =
                    |o: &ScanItem| item.path.starts_with(&o.path) || o.path.starts_with(&item.path);
                if !items.iter().any(overlaps) {
                    emit(ScanEvent::Item(ItemView::from(&item)));
                    items.push(item);
                }
            }
        }
    });
    cx.check_cancel()?;
    // Takılı olmayan diskteki proje klasörü sessizce atlanmasın.
    let missing = cx.settings.scan_folders.iter().filter(|f| std::fs::read_dir(f).is_err()).count();
    if missing > 0 {
        emit(ScanEvent::Unreadable(missing as u64));
    }
    emit(ScanEvent::Finished { total: items.iter().map(|i| i.fingerprint.bytes).sum() });
    Ok(items)
}
