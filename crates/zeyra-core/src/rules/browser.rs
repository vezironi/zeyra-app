use super::children;
use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::scan::{Rule, ScanContext};
use std::path::PathBuf;

/// Yalnızca önbellek klasörleri; çerez, geçmiş, parola ve oturum verisi asla listelenmez.
pub struct BrowserCache;

/// Görünen ad ve süreç adları (`.exe` olmadan).
const PROCESSES: [(&str, &[&str]); 4] = [
    ("Chrome", &["chrome", "google-chrome"]),
    ("Edge", &["msedge"]),
    ("Brave", &["brave", "brave-browser"]),
    // Bazı Linux sürümlerinde Firefox'un ana süreci GeckoMain adıyla görünür.
    ("Firefox", &["firefox", "firefox-bin", "firefox-esr", "geckomain"]),
];

/// `owner` adlı tarayıcı, çalışan süreçler arasında mı?
pub fn is_running(owner: &str, processes: &[String]) -> bool {
    let Some((_, names)) = PROCESSES.iter().find(|(o, _)| *o == owner) else { return false };
    processes.iter().any(|p| {
        let p = p.to_lowercase();
        names.contains(&p.strip_suffix(".exe").unwrap_or(&p))
    })
}

/// Açık olan ilk desteklenen tarayıcı.
pub fn running_browser(processes: &[String]) -> Option<String> {
    PROCESSES.iter().map(|(o, _)| *o).find(|o| is_running(o, processes)).map(str::to_owned)
}

pub(super) fn all_process_names() -> Vec<String> {
    PROCESSES.iter().flat_map(|(_, names)| *names).map(|n| n.to_string()).collect()
}

impl Rule for BrowserCache {
    fn category(&self) -> Category {
        Category::BrowserCache
    }

    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        let d = &cx.dirs;
        let win = |parts: &[&str]| parts.iter().fold(d.local_data.clone(), |p, s| p.join(s));
        let (chromium, firefox, caches): (Vec<(&str, PathBuf)>, Vec<PathBuf>, &[&str]) = if cfg!(windows) {
            (
                vec![
                    ("Chrome", win(&["Google", "Chrome", "User Data"])),
                    ("Edge", win(&["Microsoft", "Edge", "User Data"])),
                    ("Brave", win(&["BraveSoftware", "Brave-Browser", "User Data"])),
                ],
                vec![win(&["Mozilla", "Firefox", "Profiles"])],
                &["Cache", "Code Cache", "GPUCache"],
            )
        } else {
            (
                vec![
                    ("Chrome", d.cache.join("google-chrome")),
                    ("Edge", d.cache.join("microsoft-edge")),
                    ("Brave", d.cache.join("BraveSoftware/Brave-Browser")),
                ],
                // İkincisi: Ubuntu'nun varsayılan Snap kurulumu.
                vec![
                    d.cache.join("mozilla/firefox"),
                    d.home.join("snap/firefox/common/.cache/mozilla/firefox"),
                ],
                &["Cache", "Code Cache"],
            )
        };

        let mut found: Vec<(&str, String, PathBuf)> = vec![];
        for (owner, root) in chromium {
            for profile in children(&root) {
                let name = profile.file_name().unwrap_or_default().to_string_lossy().into_owned();
                if name == "Default" || name.starts_with("Profile ") {
                    for cache in caches {
                        found.push((owner, format!("{owner}, {name}, {cache}"), profile.join(cache)));
                    }
                }
            }
        }
        for profile in firefox.iter().flat_map(|root| children(root)) {
            let name = profile.file_name().unwrap_or_default().to_string_lossy().into_owned();
            found.push(("Firefox", format!("Firefox, {name}"), profile.join("cache2")));
        }

        let mut out = vec![];
        for (owner, label, path) in found {
            if let Some(mut item) = cx.item(Category::BrowserCache, Safety::Safe, label, &path)? {
                item.blocked_by = is_running(owner, &cx.running).then(|| owner.to_string());
                item.owner = Some(owner.to_string());
                out.push(item);
            }
        }
        Ok(out)
    }
}
