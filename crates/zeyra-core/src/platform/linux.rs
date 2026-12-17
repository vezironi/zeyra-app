use super::HardLink;
use crate::model::Reason;
use crate::trash::VolumeQuota;
use std::ffi::OsStr;
use std::fs::Metadata;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub fn is_cloud_only(_meta: &Metadata) -> bool {
    false
}

pub fn disk_usage(_path: &Path, meta: &Metadata) -> u64 {
    meta.blocks() * 512
}

/// Dosyanın diskteki kimliği: hangi yoldan bakılırsa bakılsın aynıdır.
pub fn file_identity(path: &Path) -> Option<HardLink> {
    let meta = path.symlink_metadata().ok()?;
    Some(HardLink { id: (meta.dev(), meta.ino()), links: meta.nlink() })
}

/// Aynı dosya sistemi iki yere bağlıysa ikisinde de aynıdır.
pub fn volume_id(mount: &Path) -> Option<String> {
    mount.metadata().ok().map(|m| m.dev().to_string())
}

/// Linux'ta gizlilik addadır; çağıran ayrıca bakar.
pub fn is_hidden(_meta: &Metadata) -> bool {
    false
}

/// Programlar sistem klasörlerindedir; ayrı bir liste gerekmez.
pub fn installed_locations() -> Vec<PathBuf> {
    Vec::new()
}

pub fn hard_link(_path: &Path, meta: &Metadata) -> Option<HardLink> {
    (meta.nlink() > 1).then(|| HardLink { id: (meta.dev(), meta.ino()), links: meta.nlink() })
}

/// Bağlı dosya sistemlerinin yerleri.
fn mount_points() -> Vec<PathBuf> {
    let info = std::fs::read("/proc/self/mountinfo").unwrap_or_default();
    info.split(|b| *b == b'\n').filter_map(|l| l.split(|b| *b == b' ').nth(4)).map(unescape).collect()
}

/// mountinfo boşluk gibi karakterleri `\040` biçiminde yazar.
fn unescape(s: &[u8]) -> PathBuf {
    let mut out = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let octal = s.get(i + 1..i + 4).filter(|_| s[i] == b'\\').and_then(|d| std::str::from_utf8(d).ok());
        match octal.and_then(|d| u8::from_str_radix(d, 8).ok()) {
            Some(b) => {
                out.push(b);
                i += 4;
            }
            None => {
                out.push(s[i]);
                i += 1;
            }
        }
    }
    std::ffi::OsString::from_vec(out).into()
}

/// Yolun kendisi veya altı bir bağlama noktası mı? Taşınırsa bağlı disk de çöpe gider.
/// Bağlama listesi okunamıyorsa emin olunamaz.
pub fn contains_mount(path: &Path) -> bool {
    let mounts = mount_points();
    mounts.is_empty() || mounts.iter().any(|m| m.starts_with(path))
}

/// Yolu içeren en yakın bağlama noktası.
fn mount_of(path: &Path) -> Option<PathBuf> {
    mount_points().into_iter().filter(|m| path.starts_with(m)).max_by_key(|m| m.components().count())
}

/// `…/info/ad.trashinfo` → `…/files/ad`
fn trashed_file(trash_id: &OsStr) -> Option<PathBuf> {
    let info = Path::new(trash_id);
    Some(info.parent()?.parent()?.join("files").join(info.file_stem()?))
}

pub fn can_purge(trash_id: &OsStr) -> bool {
    let real =
        trashed_file(trash_id).and_then(|f| Some(f.parent()?.canonicalize().ok()?.join(f.file_name()?)));
    real.is_some_and(|f| !contains_mount(&f))
}

/// Geri alma tek bir `rename`'dir; başka diske ya da alt birime yapılamaz.
pub fn can_restore_to(trash_id: &OsStr, parent: &Path) -> bool {
    let files = trashed_file(trash_id).and_then(|f| f.parent()?.canonicalize().ok());
    files.zip(parent.canonicalize().ok()).is_some_and(|(f, p)| same_filesystem(&f, &p))
}

/// Aradaki taşıma kopyasız yapılabilir mi? Aynı disk iki yere bağlıysa veya btrfs alt
/// birimleri farklıysa yapılamaz. İki yol da çözülmüş olmalı.
fn same_filesystem(a: &Path, b: &Path) -> bool {
    let dev = |p: &Path| p.symlink_metadata().ok().map(|m| m.dev());
    dev(a).is_some() && dev(a) == dev(b) && mount_of(a).is_some() && mount_of(a) == mount_of(b)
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
    let parent = path.parent().and_then(|p| p.canonicalize().ok());
    let Some(path) = parent.zip(path.file_name()).map(|(p, n)| p.join(n)) else { return false };
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/share")));
    let Some(trash) = data.map(|d| d.join("Trash")) else { return false };
    // Çöp klasörü başka diske bağlantı olabilir; henüz yoksa oluşacağı yere bakılır.
    let Some(trash) = trash.ancestors().find_map(|a| a.canonicalize().ok()) else { return false };
    if same_filesystem(&trash, &path) {
        return true;
    }
    let Some(top) = mount_of(&path) else { return false };
    if mount_of(&trash).as_ref() == Some(&top) || !same_filesystem(&top, &path) {
        // Kütüphane ev çöpünü seçer ama taşıma kopyaya dönüşürdü.
        return false;
    }
    // SAFETY: getuid ve access yan etkisizdir; yol sıfırla biter.
    let uid = unsafe { libc::getuid() };
    let writable = |p: &Path| {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::CString::new(p.as_os_str().as_bytes())
            .is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK | libc::X_OK) } == 0)
    };
    let usable = |p: &Path| same_filesystem(p, &path) && writable(p);
    let shared = top.join(".Trash").join(uid.to_string());
    let own = top.join(format!(".Trash-{uid}"));
    // Var olan her aday kullanılabilir olmalı; kütüphanenin hangisini seçeceği değişir.
    (shared.symlink_metadata().is_err() || usable(&shared))
        && if own.symlink_metadata().is_ok() { usable(&own) } else { writable(&top) }
}

/// `/tmp`; bellekte duruyorsa `None`.
pub fn temp_dir() -> Option<PathBuf> {
    let mut st = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: yol sıfırla biter; sonuç yalnızca çağrı başarılıysa okunur.
    let in_memory = unsafe {
        libc::statfs(c"/tmp".as_ptr(), st.as_mut_ptr()) != 0 || st.assume_init().f_type == libc::TMPFS_MAGIC
    };
    (!in_memory).then(|| "/tmp".into())
}

pub fn owned_by_me(meta: &Metadata) -> bool {
    // SAFETY: getuid yan etkisizdir.
    meta.uid() == unsafe { libc::getuid() }
}

/// Kullanıcının programlarının açık tuttuğu dosya ve çalışma klasörleri.
pub fn open_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for proc in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let dir = proc.path();
        out.extend(std::fs::read_link(dir.join("cwd")));
        let fds = std::fs::read_dir(dir.join("fd")).into_iter().flatten().flatten();
        out.extend(fds.filter_map(|fd| std::fs::read_link(fd.path()).ok()).filter(|p| p.is_absolute()));
    }
    out
}

/// Klasör, üstünden farklı bir dosya sisteminde mi?
pub fn is_other_disk(path: &Path, meta: &Metadata) -> bool {
    path.parent().and_then(|p| p.symlink_metadata().ok()).is_some_and(|p| p.dev() != meta.dev())
}

pub fn is_system_file(_meta: &Metadata) -> bool {
    false
}
