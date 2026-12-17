use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::scan::{Rule, ScanContext};

/// pip'in önbellek klasöründe yalnızca bunlar bulunur. Değişken yanlışlıkla başka bir klasörü
/// gösteriyorsa (ör. Belgeler) o klasör önerilmez.
fn looks_like_pip(dir: &std::path::Path) -> bool {
    const OWN: [&str; 5] = ["http", "http-v2", "wheels", "selfcheck", "selfcheck.json"];
    let Ok(entries) = std::fs::read_dir(dir) else { return false };
    let names: Vec<String> =
        entries.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    !names.is_empty() && names.iter().all(|n| OWN.contains(&n.as_str()))
}

/// Araçların gerektiğinde yeniden indirdiği paketler.
pub struct PackageCache;

impl Rule for PackageCache {
    fn category(&self) -> Category {
        Category::PackageCache
    }
    fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        let d = &cx.dirs;
        let (npm, pip) = if cfg!(windows) {
            (d.local_data.join("npm-cache").join("_cacache"), d.local_data.join("pip").join("Cache"))
        } else {
            (d.home.join(".npm/_cacache"), d.cache.join("pip"))
        };
        let npm = d.npm_cache.as_ref().map_or(npm, |p| p.join("_cacache"));
        let pip = d.pip_cache.clone().filter(|p| looks_like_pip(p)).unwrap_or(pip);
        let registry = d.cargo_home.join("registry");
        let mut out = vec![];
        for (label, path) in [
            ("npm", npm),
            ("pip", pip),
            ("cargo, cache", registry.join("cache")),
            ("cargo, src", registry.join("src")),
        ] {
            out.extend(cx.item(Category::PackageCache, Safety::Safe, label, &path)?);
        }
        Ok(out)
    }
}
