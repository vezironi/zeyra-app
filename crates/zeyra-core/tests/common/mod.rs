#![allow(dead_code)]
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::safety::{fingerprint, SafetyPolicy};
use zeyra_core::{Category, Safety, ScanItem};

pub struct World {
    pub dir: tempfile::TempDir,
    pub root: PathBuf,
    pub home: PathBuf,
    pub system: PathBuf,
    pub appdata: PathBuf,
    pub excluded: PathBuf,
}

/// Gerçek kullanıcı klasörlerine hiç değmeyen küçük bir sahte bilgisayar.
pub fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(dir.path()).unwrap();
    let w = World {
        home: root.join("home"),
        system: root.join("system"),
        appdata: root.join("home/AppData"),
        excluded: root.join("home/proje/node_modules/ozel"),
        root,
        dir,
    };
    for d in [&w.system, &w.appdata.join("App/Cache"), &w.excluded, &w.home.join("Documents")] {
        fs::create_dir_all(d).unwrap();
    }
    fs::write(w.system.join("x.dll"), "x").unwrap();
    fs::write(w.home.join("Documents/a.zip"), "zip").unwrap();
    fs::write(w.appdata.join("App/settings"), "s").unwrap();
    w
}

impl World {
    pub fn policy(&self) -> SafetyPolicy {
        SafetyPolicy {
            system: vec![self.system.clone()],
            home: self.home.clone(),
            app_data: vec![self.appdata.clone()],
            user_roots: vec![self.home.join("Documents")],
            programs: vec![],
            excluded: vec![self.excluded.clone()],
        }
    }

    pub fn file(&self, rel: &str, content: &str) -> PathBuf {
        let p = self.home.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, content).unwrap();
        p
    }
}

/// Dosyanın çekirdeğin ölçtüğü boyutu: Linux'ta diskte kapladığı bloklar, Windows'ta uzunluğu
/// (test dosyaları sıkıştırılmış ya da seyrek değildir).
#[allow(dead_code)]
pub fn on_disk(path: &Path) -> u64 {
    let meta = std::fs::metadata(path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.blocks() * 512
    }
    #[cfg(not(unix))]
    {
        meta.len()
    }
}

pub fn item(path: &Path) -> ScanItem {
    ScanItem {
        id: format!("id:{}", path.display()),
        category: Category::Temp,
        tool: zeyra_core::safety::Tool::Cleanup,
        safety: Safety::Review,
        label: path.file_name().unwrap().to_string_lossy().into_owned(),
        path: path.to_path_buf(),
        fingerprint: fingerprint(path).unwrap(),
        group: None,
        owner: None,
        blocked_by: None,
        reversible: true,
    }
}

/// Klasör bağlantısı: Linux'ta symlink, Windows'ta yönetici izni istemeyen junction.
pub fn link_dir(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        let ok = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link.to_string_lossy().replace("/", "\\"))
            .arg(target.to_string_lossy().replace("/", "\\"))
            .output()
            .unwrap();
        assert!(ok.status.success(), "{ok:?}");
    }
}
