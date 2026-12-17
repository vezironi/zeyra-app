use crate::safety::Tool;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

pub type ItemId = String;
pub type ScanId = String;
pub type OpId = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Category {
    Temp,
    Thumbnails,
    BrowserCache,
    PackageCache,
    CrashReports,
    ProjectArtifacts,
    SystemPackageCache,
    LargeFile,
    Duplicate,
    MapItem,
    /// Zeyra ile kaldırılan uygulamadan kalan veri.
    Leftover,
    /// Tarayıcı geçmişi dosyaları.
    BrowserHistory,
    /// Tarayıcı çerez dosyaları.
    BrowserCookies,
}

/// `Safe`: uygulamanın kendiliğinden yeniden oluşturduğu veri.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Safety {
    Safe,
    Review,
}

impl Safety {
    pub fn preselected(self) -> bool {
        self == Safety::Safe
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ItemKind {
    File,
    Dir,
}

/// Tarama ile silme arasında öğenin değişip değişmediğini anlamaya yarar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fingerprint {
    pub kind: ItemKind,
    /// Silinince açılacak yer; ağacın dışında da bağı olan hard link sayılmaz.
    pub bytes: u64,
    /// Dosya boyutlarının toplamı; çöp kotası buna göre hesaplanır.
    pub apparent: u64,
    pub files: u64,
    /// Okunamayan alt öğe sayısı.
    pub unreadable: u64,
    /// Yalnızca bulutta duran dosya sayısı.
    pub cloud_only: u64,
    /// Dosyaların adı, boyutu ve tarihinden; sıradan bağımsız.
    pub digest: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanItem {
    pub id: ItemId,
    pub category: Category,
    /// Öğeyi bulan araç; son güvenlik denetimi buna göre yapılır.
    pub tool: Tool,
    pub safety: Safety,
    pub label: String,
    pub path: PathBuf,
    pub fingerprint: Fingerprint,
    /// Aynı içerikteki dosyaların ortak numarası; gruptan en az biri yerinde kalır.
    pub group: Option<u64>,
    /// Veriyi kullanan program; silmeden önce kapalı olmalı.
    pub owner: Option<String>,
    /// Öğeyi engelleyen açık programın adı.
    pub blocked_by: Option<String>,
    pub reversible: bool,
}

/// `ScanItem`'ın arayüze giden hali; yol yalnızca gösterim içindir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemView {
    pub id: ItemId,
    pub category: Category,
    pub safety: Safety,
    pub label: String,
    pub display_path: String,
    #[ts(type = "number")]
    pub bytes: u64,
    pub blocked_by: Option<String>,
    pub reversible: bool,
}

impl From<&ScanItem> for ItemView {
    fn from(i: &ScanItem) -> Self {
        Self {
            id: i.id.clone(),
            category: i.category,
            safety: i.safety,
            label: i.label.clone(),
            display_path: i.path.display().to_string(),
            bytes: i.fingerprint.bytes,
            blocked_by: i.blocked_by.clone(),
            reversible: i.reversible,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
#[ts(export)]
pub enum Reason {
    Protected,
    Changed,
    Missing,
    InUse,
    PermissionDenied,
    TrashUnavailable,
    UnknownItem,
    Blocked,
    /// Geriye aynı içerikte sağlam bir kopya kalmayacaktı.
    LastCopy,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "status", content = "reason", rename_all = "camelCase")]
#[ts(export)]
pub enum Outcome {
    Trashed,
    Skipped(Reason),
    Failed(Reason),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ItemResult {
    pub item_id: ItemId,
    pub display_path: String,
    #[ts(type = "number")]
    pub bytes: u64,
    pub outcome: Outcome,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_is_only_preselected() {
        assert!(Safety::Safe.preselected());
        assert!(!Safety::Review.preselected());
    }
}
