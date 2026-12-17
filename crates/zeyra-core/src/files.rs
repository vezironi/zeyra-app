//! Büyük Dosyalar, Kopyalar ve Disk Haritası. Üçü de bellekteki disk dizininden beslenir;
//! silme yine `Engine::clean` üzerinden, tarama ve öğe kimliğiyle yapılır.
use crate::app::{lock, App, DiskView};
use crate::duplicates;
use crate::engine::{CleanReport, RestoreOutcome, RestoreResult, ScanSlot};
use crate::error::CoreError;
use crate::index::{
    extension_kind, holds_portable_program, holds_program_dir, in_program_area, DirId, DiskIndex, DiskUsage,
    FileRec, UsageKind,
};
use crate::model::{Category, ItemId, ItemKind, ItemView, Outcome, Safety, ScanId, ScanItem};
use crate::safety::{fingerprint, Checker, Tool};
use crate::scan::CancelToken;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;
use ts_rs::TS;

/// Büyük Dosyalar'a giren en küçük dosya; arayüz eşiği bunun üstünde seçtirir.
const LARGE_MIN: u64 = 50 << 20;
/// Haritada tek tek gösterilen öğe sayısı; kalanı toplanır.
const MAP_LIMIT: usize = 200;

#[derive(Default)]
pub(crate) struct FileTools {
    /// Bağlama noktasına göre dizinler.
    indexes: Mutex<HashMap<String, DiskIndex>>,
    /// Son kopya karşılaştırması; hiç yapılmadıysa `None`.
    duplicates: Mutex<Option<Vec<Vec<FileRec>>>>,
    cancel: Mutex<CancelToken>,
    listing: Mutex<Listing>,
}

/// Haritanın arayüze son verdiği liste; öğe kimlikleri yalnızca bunun içinde geçerlidir.
#[derive(Default)]
struct Listing {
    number: u64,
    mount: String,
    entries: Vec<(PathBuf, bool)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FileView {
    pub id: String,
    pub name: String,
    pub folder: String,
    #[ts(type = "number")]
    pub bytes: u64,
    /// Son değişiklik, Unix saniyesi.
    #[ts(type = "number")]
    pub modified: i64,
    pub kind: UsageKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LargeFiles {
    pub scan_id: ScanId,
    /// Büyükten küçüğe.
    pub files: Vec<FileView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DuplicateGroup {
    #[ts(type = "number")]
    pub bytes_each: u64,
    pub files: Vec<FileView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Duplicates {
    pub scan_id: ScanId,
    /// En çok yer açacak grup önce.
    pub groups: Vec<DuplicateGroup>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TrailStep {
    pub id: DirId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MapEntry {
    pub id: String,
    /// Klasörse içine girmek için kimliği.
    pub dir: Option<DirId>,
    pub name: String,
    #[ts(type = "number")]
    pub bytes: u64,
    pub kind: Option<UsageKind>,
    /// Sistem, program veya ayar klasörü; buradan taşınamaz.
    pub protected: bool,
    /// İçi okunamadı; boyutu bilinmiyor.
    pub unreadable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MapView {
    pub trail: Vec<TrailStep>,
    #[ts(type = "number")]
    pub bytes: u64,
    /// Büyükten küçüğe.
    pub entries: Vec<MapEntry>,
    /// Listeye sığmayan küçük öğeler.
    pub rest_count: u32,
    #[ts(type = "number")]
    pub rest_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MapPick {
    pub scan_id: ScanId,
    pub item: ItemView,
}

/// Dizin çıkarıldığından beri değişmiş veya artık seçilemeyen dosya için `None`.
fn item(
    f: &FileRec,
    category: Category,
    group: Option<u64>,
    checker: &Checker,
) -> Option<(ScanItem, FileView)> {
    let meta = std::fs::symlink_metadata(&f.path).ok()?;
    if meta.len() != f.len
        || meta.modified().ok() != f.modified
        || checker.check(&f.path, Tool::Browse).is_err()
    {
        return None;
    }
    let item = scan_item(&f.path, category, group).filter(|i| i.fingerprint.cloud_only == 0)?;
    let view = FileView {
        id: item.id.clone(),
        name: item.label.clone(),
        folder: f.path.parent().unwrap_or(Path::new("")).display().to_string(),
        bytes: item.fingerprint.bytes,
        modified: f
            .modified
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs() as i64),
        kind: f.kind,
    };
    Some((item, view))
}

fn scan_item(path: &Path, category: Category, group: Option<u64>) -> Option<ScanItem> {
    Some(ScanItem {
        id: uuid::Uuid::new_v4().to_string(),
        category,
        tool: Tool::Browse,
        safety: Safety::Review,
        label: path.file_name()?.to_string_lossy().into_owned(),
        path: path.to_owned(),
        fingerprint: fingerprint(path).ok()?,
        group,
        owner: None,
        blocked_by: None,
        reversible: true,
    })
}

/// Kopyası silinse de hiçbir programın bozulmayacağı türler.
fn is_content(kind: UsageKind) -> bool {
    use UsageKind::*;
    matches!(kind, Documents | Photos | Videos | Music | Archives)
}

impl App {
    pub(crate) fn store_index(&self, mount: &str, index: DiskIndex) {
        lock(&self.files.indexes).insert(mount.to_owned(), index);
    }

    /// Bellekte dizini olmayan diskleri (`force` ise hepsini) gezer. Süren bir ölçüm varsa bitmesini bekler.
    pub fn build_index(&self, disks: &[DiskView], force: bool, emit: &(dyn Fn(DiskUsage) + Sync)) {
        let _running = lock(&self.measuring);
        self.walk_disks(disks, &|d, _| force || !lock(&self.files.indexes).contains_key(&d.mount), emit);
    }

    pub fn large_files(&self) -> LargeFiles {
        let (items, files) = self.large_candidates(LARGE_MIN).unwrap_or_default().into_iter().unzip();
        LargeFiles { scan_id: lock(&self.engine).register_scan_in(ScanSlot::Large, items), files }
    }

    /// `min` ve üstündeki hâlâ geçerli dosyalar, büyükten küçüğe; dizin yoksa `None`.
    /// Tarama kaydetmez.
    pub(crate) fn large_candidates(&self, min: u64) -> Option<Vec<(ScanItem, FileView)>> {
        let policy = self.current_policy();
        let checker = policy.checker();
        let indexes = lock(&self.files.indexes);
        if indexes.is_empty() {
            return None;
        }
        let mut found: Vec<_> = indexes
            .values()
            .flat_map(|i| &i.files)
            .filter(|f| f.len >= min)
            .filter_map(|f| item(f, Category::LargeFile, None, &checker))
            .collect();
        found.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then_with(|| a.0.path.cmp(&b.0.path)));
        Some(found)
    }

    /// Dizindeki içerik dosyalarını karşılaştırır; sonuç `duplicates` ile alınır.
    pub fn find_duplicates(&self, progress: &(dyn Fn(u64, u64) + Sync)) -> Result<(), CoreError> {
        let cancel = CancelToken::new();
        std::mem::replace(&mut *lock(&self.files.cancel), cancel.clone()).cancel();
        // Yarıda kalan arama eski sonucu geçerliymiş gibi bırakmasın.
        *lock(&self.files.duplicates) = None;
        let excluded = self.startup().settings.excluded;
        let files: Vec<FileRec> = lock(&self.files.indexes)
            .values()
            .flat_map(|i| &i.files)
            .filter(|f| is_content(f.kind) && !f.in_project && !f.hidden)
            .filter(|f| !excluded.iter().any(|e| f.path.starts_with(e)))
            .cloned()
            .collect();
        let groups = duplicates::find(files, &cancel, progress).ok_or(CoreError::Cancelled)?;
        *lock(&self.files.duplicates) = Some(groups);
        Ok(())
    }

    pub fn cancel_duplicates(&self) {
        lock(&self.files.cancel).cancel();
    }

    /// Son karşılaştırmanın hâlâ geçerli grupları.
    pub fn duplicates(&self) -> Duplicates {
        let mut items = Vec::new();
        let mut groups = Vec::new();
        for found in self.duplicate_candidates().unwrap_or_default() {
            let (group_items, files): (Vec<_>, Vec<FileView>) = found.into_iter().unzip();
            items.extend(group_items);
            groups.push(DuplicateGroup {
                // Hard link'i olan kopya yer açmaz görünür; grubun boyutu en büyüğüdür.
                bytes_each: files.iter().map(|f| f.bytes).max().unwrap_or(0),
                files,
            });
        }
        Duplicates { scan_id: lock(&self.engine).register_scan_in(ScanSlot::Duplicates, items), groups }
    }

    /// Son karşılaştırmanın hâlâ en az iki geçerli dosyası olan grupları; hiç karşılaştırılmadıysa
    /// `None`. Tarama kaydetmez.
    pub(crate) fn duplicate_candidates(&self) -> Option<Vec<Vec<(ScanItem, FileView)>>> {
        let policy = self.current_policy();
        let checker = policy.checker();
        let stored = lock(&self.files.duplicates);
        let groups = stored.as_ref()?.iter().enumerate().filter_map(|(n, group)| {
            let found: Vec<_> =
                group.iter().filter_map(|f| item(f, Category::Duplicate, Some(n as u64), &checker)).collect();
            (found.len() > 1).then_some(found)
        });
        Some(groups.collect())
    }

    /// Klasörün içi. Boyutlar dizinden, dosyalar diskin şu anki halinden gelir.
    pub fn map_list(&self, mount: &str, dir: DirId) -> Result<MapView, CoreError> {
        let policy = self.current_policy();
        let checker = policy.checker();
        let indexes = lock(&self.files.indexes);
        let tree = &indexes.get(mount).ok_or(CoreError::ScanExpired)?.tree;
        if !tree.contains(dir) {
            return Err(CoreError::ScanExpired);
        }
        let path = tree.path(dir);
        let home = policy.home.clone();
        let mut found: Vec<(PathBuf, MapEntry)> = Vec::new();
        for d in tree.dirs(dir) {
            let path = path.join(tree.name(d));
            if (tree.bytes(d) > 0 || tree.unreadable(d)) && path.symlink_metadata().is_ok() {
                let name = tree.name(d).to_string_lossy().into_owned();
                let protected = tree.holds_programs(d);
                let entry = MapEntry {
                    id: String::new(),
                    dir: Some(d),
                    name,
                    bytes: tree.bytes(d),
                    kind: None,
                    protected,
                    unreadable: tree.unreadable(d),
                };
                found.push((path, entry));
            }
        }
        for e in std::fs::read_dir(&path)?.flatten() {
            let Ok(meta) = e.metadata() else { continue };
            let bytes = if meta.is_file() { crate::platform::disk_usage(&e.path(), &meta) } else { 0 };
            if bytes > 0 {
                let ext =
                    e.path().extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                let name = e.file_name().to_string_lossy().into_owned();
                let kind = Some(extension_kind(&ext));
                found.push((
                    e.path(),
                    MapEntry {
                        id: String::new(),
                        dir: None,
                        name,
                        bytes,
                        kind,
                        protected: false,
                        unreadable: false,
                    },
                ));
            }
        }
        found.sort_by(|a, b| b.1.bytes.cmp(&a.1.bytes).then_with(|| a.1.name.cmp(&b.1.name)));
        let bytes = found.iter().map(|f| f.1.bytes).sum();
        let rest = found.split_off(found.len().min(MAP_LIMIT));

        let mut listing = lock(&self.files.listing);
        listing.number += 1;
        listing.mount = mount.to_owned();
        let number = listing.number;
        for (i, (path, entry)) in found.iter_mut().enumerate() {
            entry.id = format!("{number}-{i}");
            entry.protected |=
                in_program_area(Path::new(mount), &home, path) || checker.check(path, Tool::Browse).is_err();
        }
        let (entries, views) = found.into_iter().map(|(p, e)| ((p, e.protected), e)).unzip();
        listing.entries = entries;
        Ok(MapView {
            trail: tree
                .trail(dir)
                .into_iter()
                .map(|id| TrailStep { id, name: tree.name(id).to_string_lossy().into_owned() })
                .collect(),
            bytes,
            entries: views,
            rest_count: rest.len() as u32,
            rest_bytes: rest.iter().map(|r| r.1.bytes).sum(),
        })
    }

    fn listed(&self, id: &str) -> Result<(PathBuf, bool), CoreError> {
        let listing = lock(&self.files.listing);
        let (number, i) = id.split_once('-').ok_or(CoreError::ScanExpired)?;
        let i: usize = i.parse().map_err(|_| CoreError::ScanExpired)?;
        if number != listing.number.to_string() {
            return Err(CoreError::ScanExpired);
        }
        listing.entries.get(i).cloned().ok_or(CoreError::ScanExpired)
    }

    /// Haritadaki öğeyi ölçüp taşınmaya hazırlar.
    pub fn map_pick(&self, id: &str) -> Result<MapPick, CoreError> {
        let (path, protected) = self.listed(id)?;
        if protected || self.current_policy().check(&path, Tool::Browse).is_err() || holds_program_dir(&path)
        {
            return Err(CoreError::NotAllowed);
        }
        let item = scan_item(&path, Category::MapItem, None).ok_or(CoreError::ScanExpired)?;
        if item.fingerprint.unreadable > 0 {
            // İçinde ne olduğu bilinmeyen klasörü taşıtmak, boyutu ve içeriği yanlış söylemek olur.
            return Err(CoreError::PartlyUnreadable);
        }
        if item.fingerprint.cloud_only > 0 {
            // Taşımak, bulutta duran dosyaları indirtebilir.
            return Err(CoreError::CloudOnly);
        }
        let view = ItemView::from(&item);
        Ok(MapPick { scan_id: lock(&self.engine).register_scan_in(ScanSlot::Map, vec![item]), item: view })
    }

    pub fn map_path(&self, id: &str) -> Result<PathBuf, CoreError> {
        self.listed(id).map(|l| l.0)
    }

    /// Çöpe gidenleri ağaçtan düşer ki harita yeniden gezmeden doğru kalsın.
    pub(crate) fn forget_moved(&self, report: &CleanReport) {
        let mut indexes = lock(&self.files.indexes);
        for r in report.results.iter().filter(|r| r.outcome == Outcome::Trashed) {
            let path = Path::new(&r.display_path);
            if let Some((tree, dir, exact)) = owner(&mut indexes, path) {
                let bytes = if exact { tree.bytes(dir) } else { r.bytes };
                tree.shrink(dir, bytes);
            }
        }
    }

    /// Geri alınanlar haritada yeniden görünsün.
    pub(crate) fn remember_restored(&self, results: &[RestoreResult]) {
        let mut indexes = lock(&self.files.indexes);
        for r in results.iter().filter(|r| r.outcome == RestoreOutcome::Restored) {
            let path = Path::new(&r.display_path);
            let bytes = fingerprint(path).map_or(0, |f| f.bytes);
            if let Some((tree, dir, _)) = owner(&mut indexes, path) {
                tree.grow(dir, bytes);
            }
        }
    }

    /// Taşımadan önce söylenmesi gerekenler. Engel değildir; karar kullanıcınındır.
    pub fn move_warnings(&self, scan: &str, ids: &[ItemId]) -> Vec<MoveWarning> {
        let items = lock(&self.engine).items(scan, ids);
        let mut out = Vec::new();
        if items.iter().any(|i| i.fingerprint.kind == ItemKind::Dir && holds_portable_program(&i.path)) {
            out.push(MoveWarning::Program);
        }
        if items.iter().any(|i| is_synced(&i.path)) {
            out.push(MoveWarning::Synced);
        }
        // Kopyalar'ın bulduğu bir grubun son sağlam üyesi başka araçla da gidebilir.
        let going = |p: &Path| items.iter().any(|i| p.starts_with(&i.path));
        let stays = |f: &FileRec| {
            !going(&f.path)
                && std::fs::symlink_metadata(&f.path)
                    .is_ok_and(|m| m.len() == f.len && m.modified().ok() == f.modified)
        };
        if lock(&self.files.duplicates)
            .iter()
            .flatten()
            .any(|g| g.iter().any(|f| going(&f.path)) && !g.iter().any(stays))
        {
            out.push(MoveWarning::NoCopyLeft);
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum MoveWarning {
    /// Klasörde çalışan bir program var.
    Program,
    /// Eşitlenen klasör: öğe diğer cihazlardan da silinir.
    Synced,
    /// Bilinen kopyaların hiçbiri kalmıyor.
    NoCopyLeft,
}

/// Yolu içeren en özgül diskin ağacı; `/home` ayrıysa `/` değil.
fn owner<'a>(
    indexes: &'a mut HashMap<String, DiskIndex>,
    path: &Path,
) -> Option<(&'a mut crate::index::Tree, DirId, bool)> {
    let index = indexes
        .iter_mut()
        .filter(|(mount, _)| path.starts_with(mount))
        .max_by_key(|(mount, _)| Path::new(mount).components().count())?
        .1;
    let (dir, exact) = index.tree.find(path)?;
    Some((&mut index.tree, dir, exact))
}

fn is_synced(path: &Path) -> bool {
    path.iter().map(|n| n.to_string_lossy().to_lowercase()).any(|n| {
        [
            "dropbox",
            "google drive",
            "googledrive",
            "my drive",
            "icloud drive",
            "iclouddrive",
            "mega",
            "pcloud",
        ]
        .contains(&n.as_str())
            || n == "onedrive"
            || n.starts_with("onedrive - ")
    })
}
