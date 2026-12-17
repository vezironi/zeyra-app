//! Silmenin tek kapısı. Arayüz buraya yol değil, tarama ve öğe kimliği verir.
use crate::error::CoreError;
use crate::history::{History, Record, RecordState};
use crate::model::{Category, ItemId, ItemResult, OpId, Outcome, Reason, ScanId, ScanItem};
use crate::platform;
use crate::rules::syspkg::PkgCache;
use crate::rules::{is_running, running_processes};
use crate::safety::{fingerprint, resolve, revalidate, same_path, SafetyPolicy};
use crate::trash::{copy_name, RestoreError, TrashBackend, TrashEntry, VolumeQuota};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use ts_rs::TS;

pub struct Engine {
    policy: SafetyPolicy,
    trash: Box<dyn TrashBackend>,
    history: History,
    scans: Vec<Scan>,
    processes: ProcessProbe,
    /// Açık dosyaların yolları. Linux açık dosyayı da taşır; taşımadan hemen önce yeniden sorulur.
    open: OpenProbe,
    packages: Option<PkgCache>,
    /// Kopya olarak geri alınan dosyanın adına eklenen söz, arayüz dilinde.
    copy_label: String,
}

pub type OpenProbe = Box<dyn Fn() -> Vec<PathBuf> + Send>;

/// Her aracın kendi güncel taraması vardır; biri diğerininkini geçersiz kılmaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanSlot {
    Cleanup,
    Large,
    Duplicates,
    Map,
    Leftovers,
    Privacy,
}

struct Scan {
    id: ScanId,
    slot: ScanSlot,
    items: Vec<ScanItem>,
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
    /// Çöpe taşınan ama çöpte henüz bulunamayan öğeler; geri alma sonra yeniden arar.
    pub unlocated: u32,
    pub results: Vec<ItemResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
#[ts(export)]
pub enum RestoreOutcome {
    Restored,
    /// Kalıcı silme yarıda kaldığı için içeriğin bir kısmı eksik olabilir.
    RestoredPartly,
    Collision,
    /// Şu an çöpte değil. Disk takılı olmayabilir; yeniden denenebilir.
    Gone,
    /// Çöpten çıktı ama geçici adda kaldı; yeniden denemek tamamlar.
    Stranded(String),
    Failed(String),
    /// Tarayıcı verisi; tarayıcı açıkken geri getirilmez.
    BrowserOpen(String),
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
    /// Çöpte bulunamayanlar.
    pub missing: u32,
}

impl Engine {
    pub fn new(policy: SafetyPolicy, trash: Box<dyn TrashBackend>, history: History) -> Self {
        Self {
            policy,
            trash,
            history,
            scans: vec![],
            processes: Box::new(running_processes),
            open: Box::new(platform::open_paths),
            packages: PkgCache::system(),
            copy_label: crate::trash::DEFAULT_COPY_LABEL.into(),
        }
    }

    pub fn with_process_probe(mut self, processes: ProcessProbe) -> Self {
        self.processes = processes;
        self
    }

    pub fn set_copy_label(&mut self, label: &str) {
        self.copy_label = label.into();
    }

    pub fn with_open_probe(mut self, open: OpenProbe) -> Self {
        self.open = open;
        self
    }

    pub fn with_pkg_cache(mut self, packages: Option<PkgCache>) -> Self {
        self.packages = packages;
        self
    }

    /// Çalışan programların adları; taramalar tarayıcının açık olup olmadığını buna göre söyler.
    pub fn running(&self) -> Vec<String> {
        (self.processes)()
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn set_policy(&mut self, policy: SafetyPolicy) {
        self.policy = policy;
    }

    /// Temizlik taraması.
    pub fn register_scan(&mut self, items: Vec<ScanItem>) -> ScanId {
        self.register_scan_in(ScanSlot::Cleanup, items)
    }

    /// Aynı aracın yeni taraması öncekini geçersiz kılar.
    pub fn register_scan_in(&mut self, slot: ScanSlot, items: Vec<ScanItem>) -> ScanId {
        let id = uuid::Uuid::new_v4().to_string();
        self.scans.retain(|s| s.slot != slot);
        self.scans.push(Scan { id: id.clone(), slot, items });
        id
    }

    /// Bir aracın güncel taraması; hiç yapılmadıysa `None`.
    pub fn slot_items(&self, slot: ScanSlot) -> Option<(&ScanId, &[ScanItem])> {
        self.scans.iter().find(|s| s.slot == slot).map(|s| (&s.id, s.items.as_slice()))
    }

    /// Taramadaki seçili öğeler; tarama eskiyse boş.
    pub fn items(&self, scan: &str, ids: &[ItemId]) -> Vec<ScanItem> {
        let scan = self.scans.iter().find(|s| s.id == scan);
        scan.map(|s| s.items.iter().filter(|i| ids.contains(&i.id)).cloned().collect()).unwrap_or_default()
    }

    pub fn item_path(&self, scan: &str, id: &str) -> Option<PathBuf> {
        let scan = self.scans.iter().find(|s| s.id == scan)?;
        scan.items.iter().find(|i| i.id == id).map(|i| i.path.clone())
    }

    /// Seçilenleri çöpe taşır. Her tarama bir kez kullanılabilir.
    pub fn clean(
        &mut self,
        scan: &str,
        ids: &[ItemId],
        progress: &mut dyn FnMut(usize, usize),
    ) -> Result<CleanReport, CoreError> {
        let current = self.scans.iter().position(|s| s.id == scan).ok_or(CoreError::ScanExpired)?;
        let items = &self.scans[current].items;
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

        // Çöp okunamıyorsa geri alma da yapılamaz; hiç başlamayalım.
        let before: HashSet<TrashEntry> =
            self.trash.list().map_err(|_| CoreError::TrashUnreadable)?.into_iter().collect();

        // Buradan sonra tarama tüketilmiştir; ikinci istek hiçbir şey silemez.
        let items = self.scans.remove(current).items;
        let op = self.history.begin(&selected)?;

        // Bundan sonraki kayıt hataları işlemi kesmez: taşınanlar mutlaka raporlanmalı.
        // Yazılamayan durumu `recover_pending` tamamlar.
        let total = selected.len();
        let mut trashed = Vec::new();
        let mut moved: HashSet<&str> = HashSet::new();
        let mut moved_files: HashSet<(u64, u64)> = HashSet::new();
        let mut trashed_bytes = 0;
        let open = (self.open)();
        for (n, (item, record)) in selected.iter().zip(&op.records).enumerate() {
            let identity = item.group.and_then(|_| platform::file_identity(&item.path)).map(|i| i.id);
            let outcome = if item.group.is_some() && !another_copy_stays(item, &items, &moved, &moved_files) {
                Outcome::Skipped(Reason::LastCopy)
            } else {
                self.move_to_trash(item, record.id, &quotas, &open)
            };
            match &outcome {
                Outcome::Trashed => {
                    trashed_bytes += item.fingerprint.bytes;
                    trashed.push((record.id, resolve(&item.path)));
                    moved.insert(item.id.as_str());
                    moved_files.extend(identity);
                }
                Outcome::Skipped(r) => self.mark(record.id, RecordState::Skipped, r),
                Outcome::Failed(r) => self.mark(record.id, RecordState::Failed, r),
            }
            results.push(ItemResult {
                item_id: item.id.clone(),
                display_path: item.path.display().to_string(),
                bytes: item.fingerprint.bytes,
                outcome,
            });
            progress(n + 1, total);
        }

        let mut unlocated = 0;
        if !trashed.is_empty() {
            let mut new = self.trash.list().unwrap_or_default();
            new.retain(|e| !before.contains(e));
            for (record, path) in trashed {
                let entry = only_match(new.iter(), &path);
                let state = if entry.is_some() { RecordState::Trashed } else { RecordState::Unlocated };
                unlocated += u32::from(entry.is_none());
                let _ = self.history.set_state(record, state, entry, None);
            }
        }
        let _ = self.history.finish(op.id);
        Ok(CleanReport { op: op.id, trashed_bytes, unlocated, results })
    }

    /// Öğeleri disklerine göre toplar; biri bile sığmıyorsa hiçbir şey taşınmaz.
    /// Yoksa Windows yer açmak için çöpteki eski dosyaları kalıcı siler.
    fn check_quota(&self, items: &[ScanItem]) -> Result<HashMap<PathBuf, VolumeQuota>, CoreError> {
        let mut by_parent: HashMap<PathBuf, VolumeQuota> = HashMap::new();
        let mut needed: HashMap<String, (String, u64, u64)> = HashMap::new();
        for item in items.iter().filter(|i| i.reversible && i.blocked_by.is_none()) {
            let Some(parent) = item.path.parent() else { continue };
            if !by_parent.contains_key(parent) {
                let Some(q) = self.trash.quota(&item.path) else { continue };
                by_parent.insert(parent.to_owned(), q);
            }
            let q = &by_parent[parent];
            if q.enabled {
                let n = needed.entry(q.key.clone()).or_insert((q.volume.clone(), 0, q.free));
                n.1 += item.fingerprint.apparent;
            }
        }
        match needed.into_values().find(|(_, needed, free)| needed > free) {
            Some((volume, needed, free)) => Err(CoreError::QuotaExceeded { volume, needed, free }),
            None => Ok(by_parent),
        }
    }

    fn move_to_trash(
        &mut self,
        item: &ScanItem,
        record: i64,
        quotas: &HashMap<PathBuf, VolumeQuota>,
        open: &[PathBuf],
    ) -> Outcome {
        if !item.reversible || item.blocked_by.is_some() {
            return Outcome::Skipped(Reason::Blocked);
        }
        // Taramadan sonra açılmış dosya ya da içinde açık dosya olan klasör. Açık dosyalar gerçek yolla
        // gelir; öğe bir bağlantı üzerinden bulunmuş olabilir.
        let real = dunce::canonicalize(&item.path).unwrap_or_else(|_| item.path.clone());
        if open.iter().any(|o| o.starts_with(&item.path) || o.starts_with(&real)) {
            return Outcome::Skipped(Reason::InUse);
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
        // Kaydı açılamayan öğe taşınmaz; yoksa çökme sonrası izi kalmaz.
        if let Err(e) = self.history.mark_moving(record) {
            return Outcome::Failed(Reason::Other(e.to_string()));
        }
        match self.trash.put(&item.path) {
            Ok(()) => Outcome::Trashed,
            Err(r @ (Reason::TrashUnavailable | Reason::Missing)) => Outcome::Skipped(r),
            Err(r) => Outcome::Failed(r),
        }
    }

    fn mark(&mut self, record: i64, state: RecordState, reason: &Reason) {
        let text = serde_json::to_string(reason).ok();
        let _ = self.history.set_state(record, state, None, text.as_deref());
    }

    /// Sistem paket önbelleğini paket yöneticisiyle siler. Geri alınamaz; ayrı onay ister.
    /// Taramanın kalanı geçerli kalır, öğenin kendisi bir kez kullanılabilir.
    pub fn clean_system_packages(&mut self, scan: &str, id: &str) -> Result<u64, CoreError> {
        let current = self.scans.iter_mut().find(|s| s.id == scan).ok_or(CoreError::ScanExpired)?;
        let packages = self.packages.as_ref().ok_or(CoreError::ScanExpired)?;
        let items = &mut current.items;
        let found = items.iter().position(|i| i.id == id && i.category == Category::SystemPackageCache);
        let i = found.ok_or(CoreError::ScanExpired)?;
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

    /// Çöpteki öğeleri geri getirir.
    pub fn restore(
        &mut self,
        op: OpId,
        on_collision: CollisionChoice,
    ) -> Result<Vec<RestoreResult>, CoreError> {
        let mut out = Vec::new();
        let mut records = self.in_trash(op)?;
        // Veritabanının yan dosyaları (`-wal`, `-journal`) ana dosyadan sonra ele alınır.
        records.sort_by_key(|r| db_main(&r.path).is_some());
        let open_browser = crate::rules::running_browser(&(self.processes)());
        let mut mains_back: HashSet<PathBuf> = HashSet::new();
        for record in records {
            let browser_data = matches!(record.category, Category::BrowserHistory | Category::BrowserCookies);
            let outcome = match (&open_browser, db_main(&record.path)) {
                (Some(b), _) if browser_data => RestoreOutcome::BrowserOpen(b.clone()),
                // Eski günlük, yerinde olmayan veya başka bir veritabanının yanına konmaz.
                (None, Some(main)) if browser_data && !mains_back.contains(&main) => {
                    RestoreOutcome::Collision
                }
                // Bir veritabanının kopyası işe yaramaz; aynı adlı dosya varsa çöpte kalır.
                _ if browser_data => self.restore_one(&record, CollisionChoice::Skip),
                _ => self.restore_one(&record, on_collision),
            };
            if browser_data && outcome == RestoreOutcome::Restored {
                mains_back.insert(record.path.clone());
            }
            if matches!(outcome, RestoreOutcome::Restored | RestoreOutcome::RestoredPartly) {
                // Yazılamazsa sonraki deneme `Gone` der; dosya yine de yerindedir.
                let _ = self.history.set_state(record.id, RecordState::Restored, None, None);
            }
            out.push(RestoreResult {
                record: record.id,
                display_path: record.path.display().to_string(),
                outcome,
            });
        }
        Ok(out)
    }

    fn restore_one(&mut self, record: &Record, on_collision: CollisionChoice) -> RestoreOutcome {
        let entry = match self.locate(record) {
            Ok(Some(entry)) => entry,
            Ok(None) => return RestoreOutcome::Gone,
            Err(e) => return RestoreOutcome::Failed(e.to_string()),
        };
        let mut result = self.trash.restore(&entry);
        if on_collision == CollisionChoice::RestoreAsCopy {
            for n in 1..=99 {
                if !matches!(result, Err(RestoreError::Collision(_))) {
                    break;
                }
                result = self.trash.restore_as(&entry, &copy_name(&record.path, n, &self.copy_label));
            }
        }
        match result {
            Ok(()) if record.state == RecordState::PurgeFailed => RestoreOutcome::RestoredPartly,
            Ok(()) => RestoreOutcome::Restored,
            Err(RestoreError::Collision(_)) => RestoreOutcome::Collision,
            Err(RestoreError::Gone) => RestoreOutcome::Gone,
            Err(RestoreError::Stranded(p)) => RestoreOutcome::Stranded(p.display().to_string()),
            Err(RestoreError::Other(e)) => RestoreOutcome::Failed(e),
        }
    }

    /// Yalnızca bu işlemin çöpe taşıdıklarını kalıcı siler.
    pub fn purge(&mut self, op: OpId) -> Result<PurgeReport, CoreError> {
        let mut report = PurgeReport { freed_bytes: 0, failed: 0, missing: 0 };
        for record in self.in_trash(op)? {
            let entry = match self.locate(&record) {
                Ok(Some(entry)) => entry,
                Ok(None) => {
                    report.missing += 1;
                    continue;
                }
                Err(_) => {
                    report.failed += 1;
                    continue;
                }
            };
            match self.trash.purge(&entry) {
                Ok(()) => {
                    report.freed_bytes += record.bytes;
                    let _ = self.history.set_state(record.id, RecordState::Purged, None, None);
                }
                Err(Reason::Missing) => report.missing += 1,
                // Öğeye hiç dokunulmadı.
                Err(Reason::Protected) => report.failed += 1,
                Err(_) => {
                    report.failed += 1;
                    let _ = self.history.set_state(record.id, RecordState::PurgeFailed, None, None);
                }
            }
        }
        Ok(report)
    }

    /// İşlemin hâlâ çöpte sayılan kayıtları.
    fn in_trash(&self, op: OpId) -> Result<Vec<Record>, CoreError> {
        let records = self.history.get(op)?.map(|o| o.records).unwrap_or_default();
        let wanted = [RecordState::Trashed, RecordState::Unlocated, RecordState::PurgeFailed];
        Ok(records.into_iter().filter(|r| wanted.contains(&r.state)).collect())
    }

    /// Kaydın çöpteki eşi; taşırken bulunamadıysa şimdi aranır.
    fn locate(&mut self, record: &Record) -> Result<Option<TrashEntry>, CoreError> {
        if let Some(entry) = &record.trash {
            return Ok(Some(entry.clone()));
        }
        let entries = self.trash.list().map_err(|_| CoreError::TrashUnreadable)?;
        let found = self.unclaimed(&entries, record)?;
        if let Some(entry) = &found {
            self.history.set_state(record.id, RecordState::Trashed, Some(entry), None)?;
        }
        Ok(found)
    }

    /// Bu kayıt taşınırken çöpe giren ve başka kayda ait olmayan tek öğe.
    /// Çok sonra giren, kullanıcının kendi sildiği bir dosyadır.
    fn unclaimed(&self, entries: &[TrashEntry], record: &Record) -> Result<Option<TrashEntry>, CoreError> {
        let Some(since) = record.moved_at else { return Ok(None) };
        let mut free = Vec::new();
        // Çöpün saati saniyeye yuvarlanır.
        for e in entries.iter().filter(|e| (since - 2..=since + MOVE_WINDOW).contains(&e.deleted_at)) {
            if !self.history.is_claimed(e, record.id)? {
                free.push(e);
            }
        }
        Ok(only_match(free.into_iter(), &resolve(&record.path)).cloned())
    }

    /// Açılışta çağrılır: yarıda kalan işlemlerin kayıtlarını gerçekle eşler.
    /// Çöpte bulunup geri alınabilir hale gelen öğe sayısını döner.
    pub fn recover_pending(&mut self) -> Result<usize, CoreError> {
        let pending = self.history.pending()?;
        if pending.is_empty() {
            return Ok(0);
        }
        let entries = self.trash.list().map_err(|_| CoreError::TrashUnreadable)?;
        let mut recovered = 0;
        let mut ops = HashSet::new();
        for (op, _, record) in pending {
            // Taşınmaya başlamamış öğe çöpte aranmaz: oradaki, kullanıcının kendi sildiği olabilir.
            // Taşınan için önce çöpe bakılır; uygulama klasörü yeniden oluşturmuş olabilir.
            let entry = self.unclaimed(&entries, &record)?;
            let state = match &entry {
                Some(_) => RecordState::Trashed,
                None if record.state == RecordState::Pending || record.path.symlink_metadata().is_ok() => {
                    RecordState::Skipped
                }
                None => RecordState::Unlocated,
            };
            recovered += usize::from(entry.is_some());
            self.history.set_state(record.id, state, entry.as_ref(), None)?;
            ops.insert(op);
        }
        for op in ops {
            self.history.finish(op)?;
        }
        Ok(recovered)
    }
}

/// Grupta, taşınmamış ve taramadan beri değişmemiş başka bir kopya var mı?
/// Aynı dosyaya başka yoldan bakmak kopya değildir; kimlik okunamıyorsa hayır sayılır.
fn another_copy_stays(
    item: &ScanItem,
    all: &[ScanItem],
    moved: &HashSet<&str>,
    moved_files: &HashSet<(u64, u64)>,
) -> bool {
    let Some(own) = platform::file_identity(&item.path) else { return false };
    all.iter().any(|o| {
        o.group == item.group
            && o.id != item.id
            && !moved.contains(o.id.as_str())
            && platform::file_identity(&o.path)
                .is_some_and(|i| i.id != own.id && !moved_files.contains(&i.id))
            && fingerprint(&o.path).is_ok_and(|now| now == o.fingerprint)
    })
}

/// Tek bir öğenin çöpe taşınması için cömert üst sınır (saniye).
const MOVE_WINDOW: i64 = 300;

/// Bu yoldan gelen tek öğe; belirsizlikte yanlış dosyayı getirmektense hiçbiri.
fn only_match<'a>(entries: impl Iterator<Item = &'a TrashEntry>, path: &Path) -> Option<&'a TrashEntry> {
    let mut found = entries.filter(|e| same_path(&e.original_path, path));
    found.next().filter(|_| found.next().is_none())
}

/// Veritabanı yan dosyasıysa ana dosyanın yolu (`History-journal` → `History`, `cookies.sqlite-wal` → `cookies.sqlite`).
fn db_main(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    ["-journal", "-wal", "-shm"].iter().find_map(|s| name.strip_suffix(s)).map(|m| path.with_file_name(m))
}
