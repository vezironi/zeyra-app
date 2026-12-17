use super::HardLink;
use crate::model::Reason;
use crate::trash::VolumeQuota;
use std::ffi::OsStr;
use std::fs::{Metadata, OpenOptions};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows::core::{HRESULT, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, HANDLE, NO_ERROR,
};
use windows::Win32::Storage::FileSystem::{
    GetCompressedFileSizeW, GetDiskFreeSpaceExW, GetDriveTypeW, GetFileInformationByHandle,
    GetVolumeNameForVolumeMountPointW, GetVolumePathNameW, MoveFileExW, BY_HANDLE_FILE_INFORMATION,
    FILE_ATTRIBUTE_COMPRESSED, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_OFFLINE,
    FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_ATTRIBUTE_SPARSE_FILE,
    FILE_ATTRIBUTE_SYSTEM, INVALID_FILE_SIZE, MOVE_FILE_FLAGS,
};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::Shell::{
    SHQueryRecycleBinW, COPYENGINE_E_ACCESS_DENIED_DEST, COPYENGINE_E_ACCESS_DENIED_SRC,
    COPYENGINE_E_RECYCLE_BIN_NOT_FOUND, COPYENGINE_E_RECYCLE_FORCE_NUKE, COPYENGINE_E_RECYCLE_PATH_TOO_LONG,
    COPYENGINE_E_RECYCLE_SIZE_TOO_BIG, COPYENGINE_E_REQUIRES_ELEVATION, COPYENGINE_E_SHARING_VIOLATION_DEST,
    COPYENGINE_E_SHARING_VIOLATION_SRC, SHQUERYRBINFO,
};

/// winbase.h: sabit disk.
const DRIVE_FIXED: u32 = 3;

/// Bundan küçük dosyalarda hard link aranmaz: her dosyayı açmak taramayı çok yavaşlatır.
const HARD_LINK_MIN: u64 = 64 * 1024;

pub(crate) fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

pub fn is_cloud_only(meta: &Metadata) -> bool {
    let mask =
        FILE_ATTRIBUTE_OFFLINE.0 | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_RECALL_ON_OPEN.0;
    meta.file_attributes() & mask != 0
}

pub fn disk_usage(path: &Path, meta: &Metadata) -> u64 {
    if is_cloud_only(meta) {
        return 0;
    }
    if meta.file_attributes() & (FILE_ATTRIBUTE_COMPRESSED.0 | FILE_ATTRIBUTE_SPARSE_FILE.0) == 0 {
        return meta.len();
    }
    let name = wide(path);
    let mut high = 0u32;
    // SAFETY: `name` sıfırla biter ve çağrı boyunca yaşar.
    let low = unsafe { GetCompressedFileSizeW(PCWSTR(name.as_ptr()), Some(&mut high)) };
    if low == INVALID_FILE_SIZE && unsafe { GetLastError() } != NO_ERROR {
        return meta.len();
    }
    (u64::from(high) << 32) | u64::from(low)
}

pub fn hard_link(path: &Path, meta: &Metadata) -> Option<HardLink> {
    if meta.len() < HARD_LINK_MIN || is_cloud_only(meta) {
        return None;
    }
    file_identity(path).filter(|l| l.links > 1)
}

/// Dosyanın diskteki kimliği: hangi yoldan bakılırsa bakılsın aynıdır.
pub fn file_identity(path: &Path) -> Option<HardLink> {
    // Erişim hakkı istemeden açmak içeriği okumaz ve kullanımdaki dosyada da çalışır.
    let file = OpenOptions::new().access_mode(0).share_mode(7).open(path).ok()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: tanıtıcı `file` yaşadıkça geçerlidir.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }.ok()?;
    Some(HardLink {
        id: (
            u64::from(info.dwVolumeSerialNumber),
            (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        ),
        links: u64::from(info.nNumberOfLinks),
    })
}

/// Diskin değişmeyen kimliği; iki yere bağlı disk ikisinde de aynıdır.
pub fn volume_id(mount: &Path) -> Option<String> {
    let mut name = wide(mount);
    if name.len() >= 2 && name[name.len() - 2] != u16::from(b'\\') {
        name.insert(name.len() - 1, u16::from(b'\\'));
    }
    let mut id = [0u16; 64];
    // SAFETY: ad sıfırla biter, tampon çağrı boyunca yaşar.
    unsafe { GetVolumeNameForVolumeMountPointW(PCWSTR(name.as_ptr()), &mut id) }.ok()?;
    Some(text(&id))
}

pub fn is_hidden(meta: &Metadata) -> bool {
    meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN.0 != 0
}

/// Kurulu programların kaldırma kayıtlarında yazan klasörleri.
pub fn installed_locations() -> Vec<PathBuf> {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};
    let keys = [
        (LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];
    let mut out = Vec::new();
    for (root, path) in keys {
        let Ok(list) = root.open(path) else { continue };
        for name in list.keys().into_iter().flatten() {
            let location = list.open(&name).and_then(|k| k.get_string("InstallLocation")).unwrap_or_default();
            let location = location.trim().trim_matches('"').trim_end_matches('\\');
            if !location.is_empty() {
                out.push(PathBuf::from(location));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Windows'ta diskler klasöre junction ile bağlanır; kabuk junction'ın içini silmez.
pub fn contains_mount(_path: &Path) -> bool {
    false
}

pub fn can_purge(_trash_id: &OsStr) -> bool {
    true
}

pub fn can_restore_to(_trash_id: &OsStr, _parent: &Path) -> bool {
    true
}

/// Yeniden adlandırır; hedef varsa `AlreadyExists`. `std::fs::rename` ise üzerine yazar.
pub fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    let (from, to) = (wide(from), wide(to));
    // SAFETY: iki metin de sıfırla biter ve çağrı boyunca yaşar.
    unsafe { MoveFileExW(PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()), MOVE_FILE_FLAGS(0)) }
        .map_err(|_| std::io::Error::last_os_error())
}

pub fn system_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> =
        ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData"]
            .iter()
            .filter_map(std::env::var_os)
            .map(PathBuf::from)
            .collect();
    // Ortam değişkenleri eksik ya da değiştirilmiş olabilir.
    dirs.extend(
        [r"C:\Windows", r"C:\Program Files", r"C:\Program Files (x86)", r"C:\ProgramData"].map(PathBuf::from),
    );
    dirs
}

/// Uygulama ayarları ve verisi (ev klasörüne göre).
pub fn app_data_dirs(home: &Path) -> Vec<PathBuf> {
    let app = home.join("AppData");
    vec![app.join("Local"), app.join("LocalLow"), app.join("Roaming"), app]
}

/// Çöp işleminin hata kodunu kullanıcıya anlatılabilir nedene çevirir.
pub fn trash_reason(code: i32) -> Option<Reason> {
    // Kabuk, içinde açık dosya olan klasörü "hedef" koduyla bildirir.
    let is = |list: &[HRESULT]| list.iter().any(|h| h.0 == code);
    if is(&[
        COPYENGINE_E_SHARING_VIOLATION_SRC,
        COPYENGINE_E_SHARING_VIOLATION_DEST,
        ERROR_SHARING_VIOLATION.to_hresult(),
    ]) {
        Some(Reason::InUse)
    } else if is(&[
        COPYENGINE_E_ACCESS_DENIED_SRC,
        COPYENGINE_E_ACCESS_DENIED_DEST,
        COPYENGINE_E_REQUIRES_ELEVATION,
        ERROR_ACCESS_DENIED.to_hresult(),
    ]) {
        Some(Reason::PermissionDenied)
    } else if is(&[
        COPYENGINE_E_RECYCLE_FORCE_NUKE,
        COPYENGINE_E_RECYCLE_SIZE_TOO_BIG,
        COPYENGINE_E_RECYCLE_PATH_TOO_LONG,
        COPYENGINE_E_RECYCLE_BIN_NOT_FOUND,
    ]) {
        Some(Reason::TrashUnavailable)
    } else {
        None
    }
}

pub fn trash_available(path: &Path) -> bool {
    volume(path).is_some_and(|v| v.enabled)
}

const EXPLORER: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume";
const POLICIES: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";

struct Volume {
    /// Sıfırla biten kök, örneğin `C:\`.
    root: Vec<u16>,
    /// Kayıt defteri anahtarı; diskin GUID'ini içerir.
    key: String,
    enabled: bool,
}

/// Dosyanın diski ve orada çöpün açık olup olmadığı. Disk anlaşılamazsa `None`.
fn volume(path: &Path) -> Option<Volume> {
    let name = wide(path);
    let mut root = vec![0u16; 1024];
    let mut id = [0u16; 64];
    // SAFETY: bütün metinler sıfırla biter, tamponlar çağrı boyunca yaşar.
    unsafe {
        GetVolumePathNameW(PCWSTR(name.as_ptr()), &mut root).ok()?;
        if GetDriveTypeW(PCWSTR(root.as_ptr())) != DRIVE_FIXED {
            // Ağ ve çıkarılabilir disklerde çöp güvenilir değildir.
            return Some(Volume { root, key: String::new(), enabled: false });
        }
        GetVolumeNameForVolumeMountPointW(PCWSTR(root.as_ptr()), &mut id).ok()?;
    }
    let guid = text(&id); // \\?\Volume{...}\
    let key = format!(r"{EXPLORER}\{}", &guid[guid.find("{")?..=guid.find("}")?]);
    let disabled = reg_dword(&key, "NukeOnDelete").unwrap_or(0) != 0
        || reg_dword(POLICIES, "NoRecycleFiles").unwrap_or(0) != 0;
    Some(Volume { root, key, enabled: !disabled })
}

/// Kota okunamıyorsa çöp kapalı sayılır: sığdığı bilinmeyen öğe eski öğeleri sildirebilir.
pub fn trash_quota(path: &Path) -> Option<VolumeQuota> {
    Some(known_quota(path).unwrap_or_else(|| VolumeQuota {
        key: String::new(),
        volume: path.display().to_string(),
        free: 0,
        enabled: false,
    }))
}

fn known_quota(path: &Path) -> Option<VolumeQuota> {
    let v = volume(path)?;
    let label = text(&v.root);
    if !v.enabled {
        return Some(VolumeQuota { key: v.key, volume: label, free: 0, enabled: false });
    }
    let root = PCWSTR(v.root.as_ptr());
    let mut info =
        SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    // SAFETY: `root` sıfırla biter ve `v` yaşadıkça geçerlidir.
    unsafe { SHQueryRecycleBinW(root, &mut info) }.ok()?;
    let capacity = match reg_dword(&v.key, "MaxCapacity") {
        Some(mb) => u64::from(mb),
        None => {
            let mut total = 0u64;
            // SAFETY: yukarıdaki gibi.
            unsafe { GetDiskFreeSpaceExW(root, None, Some(&mut total), None) }.ok()?;
            total / 20 / (1024 * 1024)
        }
    };
    let free = crate::trash::free_quota(capacity, info.i64Size.max(0) as u64);
    Some(VolumeQuota { key: v.key, volume: label, free, enabled: true })
}

fn text(buf: &[u16]) -> String {
    String::from_utf16_lossy(&buf[..buf.iter().position(|c| *c == 0).unwrap_or(buf.len())])
}

fn reg_dword(key: &str, value: &str) -> Option<u32> {
    let (key, value) = (wide(Path::new(key)), wide(Path::new(value)));
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: tampon 4 bayttır ve tür REG_DWORD ile sınırlıdır.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut data as *mut u32).cast()),
            Some(&mut size),
        )
    };
    (status == NO_ERROR).then_some(data)
}

/// `%TEMP%`. Değişken kişisel bir klasöre yönlendirilmiş olabilir; adı
/// "temp" ya da "tmp" değilse içindekiler geçici sayılmaz.
pub fn temp_dir() -> Option<PathBuf> {
    let dir = dunce::canonicalize(std::env::temp_dir()).ok()?;
    let name = dir.file_name()?.to_string_lossy().to_lowercase();
    ["temp", "tmp"].contains(&name.as_str()).then_some(dir)
}

pub fn owned_by_me(_meta: &Metadata) -> bool {
    true
}

/// Windows açık dosyayı taşımayı reddeder; önceden aramak gerekmez.
pub fn open_paths() -> Vec<PathBuf> {
    Vec::new()
}

/// Klasöre bağlanan diskler junction'dır; `is_link` onları zaten ayırır.
pub fn is_other_disk(_path: &Path, _meta: &Metadata) -> bool {
    false
}

/// Windows'un "sistem" işareti koyduğu dosya (`desktop.ini`, kayıt defteri günlükleri).
pub fn is_system_file(meta: &Metadata) -> bool {
    meta.is_file() && meta.file_attributes() & FILE_ATTRIBUTE_SYSTEM.0 != 0
}
