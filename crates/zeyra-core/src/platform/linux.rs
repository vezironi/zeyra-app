use super::HardLink;
use crate::model::Reason;
use crate::trash::VolumeQuota;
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

pub fn trash_reason(_code: i32) -> Option<Reason> {
    None
}

pub fn trash_quota(_path: &Path) -> Option<VolumeQuota> {
    None
}

/// Dosya, kendi diskindeki çöpe gidebilir mi? Gidemezse kütüphane onu ev diskine
/// kopyalardı; büyük veride bu, yer açmak yerine doldurur.
pub fn trash_available(path: &Path) -> bool {
    let dev = |p: &Path| p.symlink_metadata().ok().map(|m| m.dev());
    let Some(own) = dev(path) else { return false };
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")));
    let home_dev =
        data.as_deref().and_then(|d| d.ancestors().find_map(|a| a.metadata().ok())).map(|m| m.dev());
    if home_dev == Some(own) {
        return true;
    }
    let Some(top) = path.ancestors().skip(1).take_while(|p| dev(p) == Some(own)).last() else { return false };
    // SAFETY: getuid ve access yan etkisizdir; yol sıfırla biter.
    let uid = unsafe { libc::getuid() };
    let writable = |p: &Path| {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::CString::new(p.as_os_str().as_bytes())
            .is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK | libc::X_OK) } == 0)
    };
    let own_trash = top.join(format!(".Trash-{uid}"));
    writable(&top.join(".Trash").join(uid.to_string()))
        || writable(&own_trash)
        || (!own_trash.exists() && writable(top))
}
