use crate::error::CoreError;
use crate::model::{Category, Safety, ScanItem};
use crate::scan::{Rule, ScanContext};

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
        let registry = d.cargo_home.join("registry");
        let mut out = vec![];
        for (label, path) in [
            ("npm", npm),
            ("pip", pip),
            ("cargo · cache", registry.join("cache")),
            ("cargo · src", registry.join("src")),
        ] {
            out.extend(cx.item(Category::PackageCache, Safety::Safe, label, &path)?);
        }
        Ok(out)
    }
}
