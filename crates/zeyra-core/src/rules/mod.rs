//! Temizlik kategorileri. Yalnızca burada tanımlı yerler listelenir; ada bakarak tahmin yapılmaz.
mod browser;
mod crash;
mod dev;
mod packages;
pub mod syspkg;
mod temp;
mod thumbs;

use crate::scan::Rule;
use std::path::{Path, PathBuf};

pub use browser::{is_running, running_browser};

pub fn default_rules() -> Vec<Box<dyn Rule>> {
    // Yavaş olanlar sonda: sonuçlar bu sırayla yayınlanır.
    vec![
        Box::new(thumbs::Thumbnails),
        Box::new(crash::CrashReports),
        Box::new(browser::BrowserCache),
        Box::new(packages::PackageCache),
        Box::new(syspkg::SystemPackages),
        Box::new(temp::Temp),
        Box::new(dev::ProjectArtifacts),
    ]
}

/// Çalışan programların adları. Liste alınamazsa bütün tarayıcılar açık varsayılır.
pub fn running_processes() -> Vec<String> {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
    let Ok(mut sys) = System::new() else { return browser::all_process_names() };
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    sys.processes().values().map(|p| p.name().to_string_lossy().into_owned()).collect()
}

/// Klasörün doğrudan altındakiler; klasör yoksa boş.
fn children(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}
