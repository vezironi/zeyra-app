use super::HardLink;
use std::fs::{Metadata, OpenOptions};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, HANDLE, NO_ERROR};
use windows::Win32::Storage::FileSystem::{
    GetCompressedFileSizeW, GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    FILE_ATTRIBUTE_COMPRESSED, FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
    FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_ATTRIBUTE_SPARSE_FILE, INVALID_FILE_SIZE,
};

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
    // Erişim hakkı istemeden açmak içeriği okumaz ve kullanımdaki dosyada da çalışır.
    let file = OpenOptions::new().access_mode(0).share_mode(7).open(path).ok()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: tanıtıcı `file` yaşadıkça geçerlidir.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }.ok()?;
    (info.nNumberOfLinks > 1).then(|| HardLink {
        id: (
            u64::from(info.dwVolumeSerialNumber),
            (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        ),
        links: u64::from(info.nNumberOfLinks),
    })
}

/// Bağlama noktaları Windows'ta junction'dır; `is_link` yakalar.
pub fn is_mount_point(_path: &Path, _meta: &Metadata) -> bool {
    false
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
