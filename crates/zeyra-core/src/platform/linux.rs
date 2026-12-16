use super::HardLink;
use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub fn is_cloud_only(_meta: &Metadata) -> bool {
    false
}

pub fn disk_usage(_path: &Path, meta: &Metadata) -> u64 {
    meta.blocks() * 512
}

pub fn hard_link(_path: &Path, meta: &Metadata) -> Option<HardLink> {
    (meta.nlink() > 1).then(|| HardLink { id: (meta.dev(), meta.ino()), links: meta.nlink() })
}

/// `path` başka bir dosya sisteminin bağlandığı yer mi?
pub fn is_mount_point(path: &Path, meta: &Metadata) -> bool {
    path.parent().and_then(|p| p.symlink_metadata().ok()).is_some_and(|p| p.dev() != meta.dev())
}

pub fn system_dirs() -> Vec<PathBuf> {
    [
        "/usr", "/etc", "/boot", "/bin", "/sbin", "/lib", "/lib64", "/opt", "/var", "/root", "/proc", "/sys",
        "/dev", "/run",
    ]
    .iter()
    .map(PathBuf::from)
    .collect()
}

/// Uygulama ayarları ve verisi (ev klasörüne göre).
pub fn app_data_dirs(home: &Path) -> Vec<PathBuf> {
    [".config", ".local", ".local/share", ".cache", ".mozilla", ".var", "snap"]
        .iter()
        .map(|d| home.join(d))
        .collect()
}
