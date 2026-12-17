//! Zeyra ile kaldırılan uygulamaların kalıntıları. Yalnızca bilinen veri klasörlerinde, tam ad
//! veya kimlikle aranır; benzerlik tahmini yapılmaz. Bulunanlar İncele sınıfındadır.
use super::Removed;
use crate::app::{lock, App};
use crate::engine::ScanSlot;
use crate::model::{Category, ItemView, Safety, ScanId, ScanItem};
use crate::safety::{fingerprint, Tool};
use serde::Serialize;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// Başka uygulamalarla paylaşılan klasör adları; kalıntı diye önerilmez.
const COMMON: [&str; 8] =
    ["microsoft", "google", "mozilla", "packages", "programs", "common files", "temp", "cache"];

/// Kullanıcının kendi dosyalarını tuttuğu klasörler; içlerindeki "kurulum klasörü" kalıntı sayılmaz.
fn personal_folders(home: &Path) -> Vec<PathBuf> {
    let english = ["Documents", "Desktop", "Downloads", "Pictures", "Music", "Videos", "OneDrive"];
    let mut out: Vec<PathBuf> = english.iter().map(|n| home.join(n)).collect();
    // Linux'ta yerelleştirilmiş adlar (ör. Belgeler) ve Windows'ta taşınmış klasörler.
    for d in [dirs::document_dir(), dirs::desktop_dir(), dirs::download_dir(), dirs::picture_dir()] {
        out.extend(d.and_then(|d| dunce::canonicalize(d).ok()).filter(|d| d.starts_with(home)));
    }
    out
}

pub struct LeftoverDirs {
    /// Windows: Roaming, Local, Local\Programs. Linux: ~/.config, ~/.local/share, ~/.cache.
    pub roots: Vec<PathBuf>,
    /// Windows Store paket verileri (`%LOCALAPPDATA%\Packages`).
    pub packages: Option<PathBuf>,
    /// `~/.var/app`
    pub flatpak: Option<PathBuf>,
    /// `~/snap`
    pub snap: Option<PathBuf>,
    pub home: PathBuf,
}

impl LeftoverDirs {
    pub fn current() -> Self {
        let home = dirs::home_dir().and_then(|h| dunce::canonicalize(h).ok()).unwrap_or_default();
        if cfg!(windows) {
            let env = |v: &str| std::env::var_os(v).map(PathBuf::from);
            let local = env("LOCALAPPDATA");
            Self {
                roots: [env("APPDATA"), local.clone(), local.as_ref().map(|l| l.join("Programs"))]
                    .into_iter()
                    .flatten()
                    .collect(),
                packages: local.map(|l| l.join("Packages")),
                flatpak: None,
                snap: None,
                home,
            }
        } else {
            Self {
                roots: vec![home.join(".config"), home.join(".local/share"), home.join(".cache")],
                packages: None,
                flatpak: Some(home.join(".var/app")),
                snap: Some(home.join("snap")),
                home,
            }
        }
    }
}

fn usable(name: &str) -> bool {
    let n = name.trim();
    n.chars().count() >= 3
        && !COMMON.contains(&n.to_lowercase().as_str())
        && !n.contains(['/', '\\'])
        && n != ".."
}

/// Klasörün tam bu adlı alt klasörü (Windows'ta büyük/küçük harf fark etmez); bağlantılar izlenmez.
fn child(dir: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let same = if cfg!(windows) { n.to_lowercase() == name.to_lowercase() } else { n == name };
        (same && e.file_type().is_ok_and(|t| t.is_dir())).then(|| e.path())
    })
}

/// Kimliğin anlamlı parçası: kayıt anahtarı (GUID değilse) veya paket adı.
fn id_name(id: &str) -> Option<&str> {
    let key = id.rsplit(':').next()?;
    (!key.starts_with('{')).then_some(key)
}

/// Var olan aday klasörler; iç içe olanlarda dıştaki kalır.
pub fn candidates(app: &Removed, dirs: &LeftoverDirs) -> Vec<PathBuf> {
    let mut names: Vec<&str> = vec![app.name.as_str()];
    names.extend(id_name(&app.id).filter(|n| !n.eq_ignore_ascii_case(&app.name)));
    let names: Vec<&str> = names.into_iter().filter(|n| usable(n)).collect();
    let mut out = Vec::new();
    for root in &dirs.roots {
        for n in &names {
            out.extend(child(root, n));
            if usable(&app.publisher) && !app.publisher.eq_ignore_ascii_case(n) {
                out.extend(child(root, &app.publisher).and_then(|p| child(&p, n)));
            }
        }
    }
    let family = app.family.as_deref().filter(|f| usable(f));
    for dir in [&dirs.packages, &dirs.flatpak, &dirs.snap].into_iter().flatten() {
        out.extend(family.and_then(|f| child(dir, f)));
    }
    if let Some(loc) = &app.install_location {
        let real = dunce::canonicalize(loc).ok();
        let home = dunce::canonicalize(&dirs.home).unwrap_or_else(|_| dirs.home.clone());
        let personal = personal_folders(&home);
        if let Some(real) = real.filter(|r| {
            r.is_dir() && r.starts_with(&home) && *r != home && !personal.iter().any(|p| r.starts_with(p))
        }) {
            out.push(real);
        }
    }
    out.sort();
    out.dedup();
    let all = out.clone();
    out.retain(|p| !all.iter().any(|o| o != p && p.starts_with(o)));
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Leftovers {
    pub scan_id: ScanId,
    /// `label` uygulamanın adıdır.
    pub items: Vec<ItemView>,
}

impl App {
    pub fn with_leftover_dirs(mut self, dirs: LeftoverDirs) -> Self {
        self.leftover_dirs = dirs;
        self
    }

    /// Hatırlanan bütün uygulamaların kalıntılarını arar; Akıllı Bakım da bu taramayı okur.
    pub fn leftovers(&self) -> Leftovers {
        let checker = self.current_policy().checker();
        let mut items = Vec::new();
        // Kurulu uygulamalar bilinmeden hiçbir klasör kalıntı sayılmaz.
        let listing = self.installed_apps();
        let ready = listing.is_some();
        let installed = listing.unwrap_or_default();
        let mut removed = self.removed_apps();
        // Yeniden kurulan uygulama unutulur; verisi artık kullanılıyordur.
        let before = removed.len();
        removed.retain(|r| !installed.iter().any(|i| i.entry.id == r.id));
        if removed.len() != before {
            self.save_removed(&removed);
        }
        let in_use = |app: &Removed, path: &Path| {
            installed.iter().any(|i| {
                i.entry.name.eq_ignore_ascii_case(&app.name)
                    || (app.family.is_some() && i.family == app.family)
                    || i.install_location
                        .as_deref()
                        .is_some_and(|l| path.starts_with(l) || l.starts_with(path))
            })
        };
        for app in removed.iter().filter(|_| ready) {
            for path in candidates(app, &self.leftover_dirs) {
                if in_use(app, &path) || checker.check(&path, Tool::Cleanup).is_err() {
                    continue;
                }
                let Ok(fp) = fingerprint(&path) else { continue };
                if fp.cloud_only > 0 {
                    continue;
                }
                items.push(ScanItem {
                    id: uuid::Uuid::new_v4().to_string(),
                    category: Category::Leftover,
                    tool: Tool::Cleanup,
                    safety: Safety::Review,
                    label: app.name.clone(),
                    path,
                    fingerprint: fp,
                    group: None,
                    owner: None,
                    blocked_by: None,
                    reversible: true,
                });
            }
        }
        let views = items.iter().map(ItemView::from).collect();
        Leftovers { scan_id: lock(&self.engine).register_scan_in(ScanSlot::Leftovers, items), items: views }
    }
}
