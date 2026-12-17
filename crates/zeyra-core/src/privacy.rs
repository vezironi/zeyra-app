//! Tarayıcı geçmişi ve çerezleri. Yalnızca adı açıkça izinli dosyalar öğe olur; parola, yer imi,
//! otomatik doldurma ve oturum dosyalarına dokunulmaz. Öğeler çöpe taşınır ve geri alınabilir.
use crate::app::{lock, App};
use crate::engine::ScanSlot;
use crate::model::{Category, ItemView, Safety, ScanId, ScanItem};
use crate::platform;
use crate::rules::is_running;
use crate::safety::{fingerprint, Tool};
use serde::Serialize;
use std::path::{Path, PathBuf};
use ts_rs::TS;

const CHROMIUM_HISTORY: [&str; 3] = ["History", "History-journal", "Visited Links"];
const CHROMIUM_COOKIES: [&str; 4] =
    ["Network/Cookies", "Network/Cookies-journal", "Cookies", "Cookies-journal"];
const FIREFOX_COOKIES: [&str; 3] = ["cookies.sqlite", "cookies.sqlite-wal", "cookies.sqlite-shm"];

pub struct PrivacyDirs {
    /// Tarayıcı adı (Chrome, Edge, Brave) ve profillerin bulunduğu klasör.
    pub chromium: Vec<(String, PathBuf)>,
    /// Firefox `Profiles` klasörleri.
    pub firefox: Vec<PathBuf>,
}

impl PrivacyDirs {
    pub fn current() -> Self {
        let home = dirs::home_dir().unwrap_or_default();
        if cfg!(windows) {
            let env = |v: &str| std::env::var_os(v).map(PathBuf::from).unwrap_or_default();
            let local = env("LOCALAPPDATA");
            Self {
                chromium: vec![
                    ("Chrome".into(), local.join(r"Google\Chrome\User Data")),
                    ("Edge".into(), local.join(r"Microsoft\Edge\User Data")),
                    ("Brave".into(), local.join(r"BraveSoftware\Brave-Browser\User Data")),
                ],
                firefox: vec![env("APPDATA").join(r"Mozilla\Firefox\Profiles")],
            }
        } else {
            let config = dirs::config_dir().unwrap_or_else(|| home.join(".config"));
            Self {
                chromium: vec![
                    ("Chrome".into(), config.join("google-chrome")),
                    ("Edge".into(), config.join("microsoft-edge")),
                    ("Brave".into(), config.join("BraveSoftware/Brave-Browser")),
                ],
                firefox: vec![
                    home.join(".mozilla/firefox"),
                    home.join("snap/firefox/common/.mozilla/firefox"),
                ],
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PrivacyScan {
    pub scan_id: ScanId,
    /// `label`: "Chrome, Default"; her dosya ayrı öğedir.
    pub items: Vec<ItemView>,
}

/// Bağlantı olmayan alt klasörler.
fn real_dirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut v: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir() && !platform::is_link(&m)))
        .collect();
    v.sort();
    v
}

fn plain_file(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && !platform::is_link(&m))
}

impl App {
    pub fn with_privacy_dirs(mut self, dirs: PrivacyDirs) -> Self {
        self.privacy_dirs = dirs;
        self
    }

    pub fn privacy_scan(&self) -> PrivacyScan {
        let running = lock(&self.engine).running();
        let checker = self.current_policy().checker();
        let mut found: Vec<(String, String, Category, PathBuf)> = Vec::new();
        for (owner, root) in &self.privacy_dirs.chromium {
            if !std::fs::symlink_metadata(root).is_ok_and(|m| m.is_dir() && !platform::is_link(&m)) {
                continue;
            }
            for profile in real_dirs(root) {
                let name = profile.file_name().unwrap_or_default().to_string_lossy().into_owned();
                if name != "Default" && !name.starts_with("Profile ") {
                    continue;
                }
                let label = format!("{owner}, {name}");
                let files = CHROMIUM_HISTORY
                    .iter()
                    .map(|f| (*f, Category::BrowserHistory))
                    .chain(CHROMIUM_COOKIES.iter().map(|f| (*f, Category::BrowserCookies)));
                for (f, cat) in files {
                    found.push((owner.clone(), label.clone(), cat, profile.join(f)));
                }
            }
        }
        for root in &self.privacy_dirs.firefox {
            for profile in real_dirs(root) {
                let name = profile.file_name().unwrap_or_default().to_string_lossy().into_owned();
                for f in FIREFOX_COOKIES {
                    found.push((
                        "Firefox".into(),
                        format!("Firefox, {name}"),
                        Category::BrowserCookies,
                        profile.join(f),
                    ));
                }
            }
        }
        let items: Vec<ScanItem> = found
            .into_iter()
            .filter(|(.., p)| plain_file(p) && checker.check(p, Tool::Cleanup).is_ok())
            .filter_map(|(owner, label, category, path)| {
                let fingerprint = fingerprint(&path).ok().filter(|f| f.cloud_only == 0)?;
                Some(ScanItem {
                    id: uuid::Uuid::new_v4().to_string(),
                    category,
                    tool: Tool::Cleanup,
                    safety: Safety::Review,
                    label,
                    path,
                    fingerprint,
                    group: None,
                    blocked_by: is_running(&owner, &running).then(|| owner.clone()),
                    owner: Some(owner),
                    reversible: true,
                })
            })
            .collect();
        let views = items.iter().map(ItemView::from).collect();
        PrivacyScan { scan_id: lock(&self.engine).register_scan_in(ScanSlot::Privacy, items), items: views }
    }
}
