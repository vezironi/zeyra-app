//! Silmenin tek kapısı. Arayüz buraya yol değil, tarama ve öğe kimliği verir.
use crate::error::CoreError;
use crate::history::{History, Record, RecordState};
use crate::model::{Category, ItemId, ItemResult, OpId, Outcome, Reason, ScanId, ScanItem};
use crate::rules::syspkg::PkgCache;
use crate::rules::{is_running, running_processes};
use crate::safety::{resolve, revalidate, same_path, SafetyPolicy};
use crate::trash::{RestoreError, TrashBackend, TrashEntry, VolumeQuota};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use ts_rs::TS;

pub struct Engine {
    policy: SafetyPolicy,
    trash: Box<dyn TrashBackend>,
    history: History,
    scan: Option<(ScanId, Vec<ScanItem>)>,
    processes: ProcessProbe,
    packages: Option<PkgCache>,
}

/// Çalışan programların adlarını verir.
pub type ProcessProbe = Box<dyn Fn() -> Vec<String> + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CleanReport {
    #[ts(type = "number")]
    pub op: OpId,
    #[ts(type = "number")]
    pub trashed_bytes: u64,
    pub results: Vec<ItemResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
#[ts(export)]
pub enum RestoreOutcome {
    Restored,
    Collision,
    Gone,
    Failed(String),
}

/// Özgün yerde aynı adlı dosya varsa ne yapılacağı. Üzerine yazma seçeneği yoktur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CollisionChoice {
    Skip,
    RestoreAsCopy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RestoreResult {
    #[ts(type = "number")]
    pub record: i64,
    pub display_path: String,
    pub outcome: RestoreOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PurgeReport {
    #[ts(type = "number")]
    pub freed_bytes: u64,
    pub failed: u32,
}

impl Engine {
    pub fn new(policy: SafetyPolicy, trash: Box<dyn TrashBackend>, history: History) -> Self {
        Self {
            policy,
            trash,
            history,
            scan: None,
            processes: Box::new(running_processes),
            packages: PkgCache::system(),
        }
    }

    pub fn with_process_probe(mut self, processes: ProcessProbe) -> Self {
        self.processes = processes;
        self
    }

    pub fn with_pkg_cache(mut self, packages: Option<PkgCache>) -> Self {
        self.packages = packages;
        self
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn set_policy(&mut self, policy: SafetyPolicy) {
        self.policy = policy;
    }

    /// Yeni tarama öncekini geçersiz kılar.
    pub fn register_scan(&mut self, items: Vec<ScanItem>) -> ScanId {
        let id = uuid::Uuid::new_v4().to_string();
        self.scan = Some((id.clone(), items));
        id
    }

    pub fn item_path(&self, scan: &str, id: &str) -> Option<PathBuf> {
        let (current, items) = self.scan.as_ref()?;
        items.iter().find(|i| current == scan && i.id == id).map(|i| i.path.clone())
    }

    /// Seçilenleri çöpe taşır. Her tarama bir kez kullanılabilir.
    pub fn clean(
        &mut self,
        scan: &str,
        ids: &[ItemId],
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<CleanReport, CoreError> {
        let items = match &self.scan {
            Some((id, items)) if id == scan => items,
            _ => return Err(CoreError::ScanExpired),
        };
        let mut seen = HashSet::new();
        let mut selected = Vec::new();
        let mut results = Vec::new();
        for id in ids.iter().filter(|id| seen.insert(*id)) {
            match items.iter().find(|i| i.id == *id) {
                Some(i) => selected.push(i.clone()),
                None => results.push(ItemResult {
                    item_id: id.clone(),
                    display_path: String::new(),
                    bytes: 0,
                    outcome: Outcome::Skipped(Reason::UnknownItem),
                }),
            }
        }
        let quotas = self.check_quota(&selected)?;

        // Buradan sonra tarama tüketilmiştir; ikinci istek hiçbir şey silemez.
        self.scan = None;
        let op = self.history.begin(&selected)?;
        let before: HashSet<OsString> =
            self.trash.list().unwrap_or_default().into_iter().map(|e| e.id).collect();

        let total = selected.len();
        let mut trashed = Vec::new();
        let mut trashed_bytes = 0;
        for (n, (item, record)) in selected.iter().zip(&op.records).enumerate() {
            let outcome = self.move_to_trash(item, &quotas);
            match &outcome {
                Outcome::Trashed => {
                    trashed_bytes += item.fingerprint.bytes;
                    trashed.push((record.id, resolve(&item.path)));
                }
                Outcome::Skipped(r) => self.mark(record.id, RecordState::Skipped, r)?,
                Outcome::Failed(r) => self.mark(record.id, RecordState::Failed, r)?,
            }
            results.push(ItemResult {
                item_id: item.id.clone(),
                display_path: item.path.display().to_string(),
                bytes: item.fingerprint.bytes,
                outcome,
            });
            progress(n + 1, total);
        }

        // Çöp kimlikleri bulunana kadar kayıtlar `Pending` kalır; uygulama burada
        // kapanırsa `recover_pending` tamamlar.
        let mut after = self.trash.list().unwrap_or_default();
        after.retain(|e| !before.contains(&e.id));
        for (record, path) in trashed {
            let entry = only_match(&after, &path, i64::MIN);
            self.history.set_state(record, RecordState::Trashed, entry.map(|e| e.id.as_os_str()), None)?;
        }
        self.history.finish(op.id)?;
        Ok(CleanReport { op: op.id, trashed_bytes, results })
    }

    /// Öğeleri disklerine göre toplar; biri bile sığmıyorsa hiçbir şey taşınmaz.
    /// Yoksa Windows yer açmak için çöpteki eski dosyaları kalıcı siler.
    fn check_quota(&self, items: &[ScanItem]) -> Result<HashMap<PathBuf, VolumeQuota>, CoreError> {
        let mut by_parent: HashMap<PathBuf, VolumeQuota> = HashMap::new();
        let mut needed: HashMap<String, (u64, u64)> = HashMap::new();
        for item in items.iter().filter(|i| i.reversible && i.blocked_by.is_none()) {
            let Some(parent) = item.path.parent() else { continue };
            if !by_parent.contains_key(parent) {
                let Some(q) = self.trash.quota(&item.path) else { continue };
                by_parent.insert(parent.to_owned(), q);
            }
            let q = &by_parent[parent];
            if q.enabled {
                let n = needed.entry(q.volume.clone()).or_insert((0, q.free));
                n.0 += item.fingerprint.apparent;
            }
        }
        match needed.into_iter().find(|(_, (needed, free))| needed > free) {
            Some((volume, (needed, free))) => Err(CoreError::QuotaExceeded { volume, needed, free }),
            None => Ok(by_parent),
        }
    }

    fn move_to_trash(&self, item: &ScanItem, quotas: &HashMap<PathBuf, VolumeQuota>) -> Outcome {
        if !item.reversible || item.blocked_by.is_some() {
            return Outcome::Skipped(Reason::Blocked);
        }
        // Program taramadan sonra açılmış olabilir.
        if item.owner.as_deref().is_some_and(|o| is_running(o, &(self.processes)())) {
            return Outcome::Skipped(Reason::Blocked);
        }
        if item.path.parent().and_then(|p| quotas.get(p)).is_some_and(|q| !q.enabled) {
            return Outcome::Skipped(Reason::TrashUnavailable);
        }
        if let Err(r) = revalidate(item, &self.policy) {
            return Outcome::Skipped(r);
        }
        match self.trash.put(&item.path) {
            Ok(()) => Outcome::Trashed,
            Err(r @ (Reason::TrashUnavailable | Reason::Missing)) => Outcome::Skipped(r),
            Err(r) => Outcome::Failed(r),
        }
    }

    fn mark(&mut self, record: i64, state: RecordState, reason: &Reason) -> Result<(), CoreError> {
        let text = serde_json::to_string(reason).ok();
        self.history.set_state(record, state, None, text.as_deref())
    }

    /// Sistem paket önbelleğini paket yöneticisiyle siler. Geri alınamaz; ayrı onay ister.
    /// Taramanın kalanı geçerli kalır, öğenin kendisi bir kez kullanılabilir.
    pub fn clean_system_packages(&mut self, scan: &str, id: &str) -> Result<u64, CoreError> {
        let (Some((current, items)), Some(packages)) = (&mut self.scan, &self.packages) else {
            return Err(CoreError::ScanExpired);
        };
        let found = items.iter().position(|i| i.id == id && i.category == Category::SystemPackageCache);
        let Some(i) = found.filter(|_| current == scan) else { return Err(CoreError::ScanExpired) };
        let item = items.remove(i);
        let op = self.history.begin(&[item])?;
        let result = packages.clean();
        let (state, reason) = match &result {
            Ok(_) => (RecordState::Purged, None),
            Err(e) => (RecordState::Failed, Some(e.to_string())),
        };
        self.history.set_state(op.records[0].id, state, None, reason.as_deref())?;
        self.history.finish(op.id)?;
        result
    }

    /// Hâlâ çöpte olan öğeleri geri getirir.
    pub fn restore(
        &mut self,
        op: OpId,
        on_collision: CollisionChoice,
    ) -> Result<Vec<RestoreResult>, CoreError> {
        let mut out = Vec::new();
        for record in self.trashed(op)? {
            let outcome = self.restore_one(&record, on_collision);
            match &outcome {
                RestoreOutcome::Restored => {
                    self.history.set_state(record.id, RecordState::Restored, None, None)?
                }
                RestoreOutcome::Gone => self.history.set_state(record.id, RecordState::Gone, None, None)?,
                RestoreOutcome::Collision | RestoreOutcome::Failed(_) => {}
            }
            out.push(RestoreResult {
                record: record.id,
                display_path: record.path.display().to_string(),
                outcome,
            });
        }
        Ok(out)
    }

    fn restore_one(&self, record: &Record, on_collision: CollisionChoice) -> RestoreOutcome {
        let Some(id) = &record.trash_id else { return RestoreOutcome::Gone };
        let mut result = self.trash.restore(id);
        if on_collision == CollisionChoice::RestoreAsCopy {
            for n in 1..=99 {
                if !matches!(result, Err(RestoreError::Collision(_))) {
                    break;
                }
                result = self.trash.restore_as(id, &copy_name(&record.path, n));
            }
        }
        match result {
            Ok(()) => RestoreOutcome::Restored,
            Err(RestoreError::Collision(_)) => RestoreOutcome::Collision,
            Err(RestoreError::Gone) => RestoreOutcome::Gone,
            Err(RestoreError::Other(e)) => RestoreOutcome::Failed(e),
        }
    }

    /// Yalnızca bu işlemin çöpe taşıdıklarını kalıcı siler.
    pub fn purge(&mut self, op: OpId) -> Result<PurgeReport, CoreError> {
        let mut report = PurgeReport { freed_bytes: 0, failed: 0 };
        for record in self.trashed(op)? {
            let result = record.trash_id.as_deref().map_or(Err(Reason::Missing), |id| self.trash.purge(id));
            match result {
                Ok(()) => {
                    report.freed_bytes += record.bytes;
                    self.history.set_state(record.id, RecordState::Purged, None, None)?;
                }
                Err(Reason::Missing) => self.history.set_state(record.id, RecordState::Gone, None, None)?,
                Err(_) => report.failed += 1,
            }
        }
        Ok(report)
    }

    fn trashed(&self, op: OpId) -> Result<Vec<Record>, CoreError> {
        let records = self.history.get(op)?.map(|o| o.records).unwrap_or_default();
        Ok(records.into_iter().filter(|r| r.state == RecordState::Trashed).collect())
    }

    /// Açılışta çağrılır: yarıda kalan işlemlerin kayıtlarını gerçekle eşler.
    /// Çöpte bulunup geri alınabilir hale gelen öğe sayısını döner.
    pub fn recover_pending(&mut self) -> Result<usize, CoreError> {
        let pending = self.history.pending()?;
        if pending.is_empty() {
            return Ok(0);
        }
        let entries = self.trash.list().map_err(|r| CoreError::Io(format!("{r:?}")))?;
        let mut recovered = 0;
        let mut ops = HashSet::new();
        for (op, started_at, record) in pending {
            // Çöpün saati saniyeye yuvarlanır. Uygulama klasörü yeniden oluşturmuş
            // olabileceği için önce çöpe bakılır.
            let entry = only_match(&entries, &resolve(&record.path), started_at - 2);
            let (state, id) = match entry {
                Some(e) => (RecordState::Trashed, Some(e.id.as_os_str())),
                None if record.path.symlink_metadata().is_ok() => (RecordState::Skipped, None),
                None => (RecordState::Gone, None),
            };
            recovered += usize::from(id.is_some());
            self.history.set_state(record.id, state, id, None)?;
            ops.insert(op);
        }
        for op in ops {
            self.history.finish(op)?;
        }
        Ok(recovered)
    }
}

/// Bu yoldan gelen tek öğe; belirsizlikte yanlış dosyayı getirmektense hiçbiri.
fn only_match<'a>(entries: &'a [TrashEntry], path: &Path, since: i64) -> Option<&'a TrashEntry> {
    let mut found = entries.iter().filter(|e| e.deleted_at >= since && same_path(&e.original_path, path));
    found.next().filter(|_| found.next().is_none())
}

/// `a.txt` → `a (geri alınan).txt`, sonra `a (geri alınan 2).txt`.
fn copy_name(path: &Path, n: u32) -> PathBuf {
    let mut name = path.file_stem().unwrap_or_default().to_owned();
    name.push(if n == 1 { " (geri alınan)".to_string() } else { format!(" (geri alınan {n})") });
    if let Some(ext) = path.extension() {
        name.push(".");
        name.push(ext);
    }
    path.with_file_name(name)
}
