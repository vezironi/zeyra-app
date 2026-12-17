//! Bir diskin neyle dolu olduğunu türlere böler. Dosya içeriği okunmaz:
//! yalnızca yer, uzantı ve dizin listesindeki boyut kullanılır.
use crate::platform;
use crate::scan::CancelToken;
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Duration;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum UsageKind {
    System,
    Apps,
    AppData,
    Developer,
    Documents,
    Photos,
    Videos,
    Music,
    Archives,
    Trash,
    Other,
    /// Dolu ama ölçülemeyen yer: izin olmayan klasörler ve dosya sisteminin kendi verisi.
    Unmeasured,
}
use UsageKind::*;

const KINDS: [UsageKind; 11] =
    [System, Apps, AppData, Developer, Documents, Photos, Videos, Music, Archives, Trash, Other];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UsagePart {
    pub kind: UsageKind,
    #[ts(type = "number")]
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DiskUsage {
    pub mount: String,
    pub parts: Vec<UsagePart>,
    /// `false`: ölçüm sürüyor, sayılar artacak.
    pub finished: bool,
    /// Unix saniyesi.
    #[ts(type = "number")]
    pub measured_at: i64,
}

struct Walk<'a> {
    mount: &'a Path,
    home: &'a Path,
    cancel: &'a CancelToken,
    totals: [AtomicU64; KINDS.len()],
}

/// `mount` diskini gezer. İptalde `None`. `progress` yarım saniyede bir ara sonuç alır.
pub fn measure(
    mount: &Path,
    home: &Path,
    cancel: &CancelToken,
    progress: &(dyn Fn(Vec<UsagePart>) + Sync),
) -> Option<Vec<UsagePart>> {
    let walk = Walk { mount, home, cancel, totals: Default::default() };
    let done = AtomicBool::new(false);
    // Bilgisayar kullanılabilir kalsın diye çekirdeklerin yarısı.
    let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(2, 8));
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().ok()?;
    std::thread::scope(|s| {
        let reporter = s.spawn(|| {
            while !done.load(Relaxed) {
                std::thread::park_timeout(Duration::from_millis(500));
                if !done.load(Relaxed) {
                    progress(walk.parts());
                }
            }
        });
        pool.scope(|s| walk.dir(mount.to_path_buf(), None, s));
        done.store(true, Relaxed);
        reporter.thread().unpark();
    });
    (!cancel.is_cancelled()).then(|| walk.parts())
}

impl Walk<'_> {
    fn parts(&self) -> Vec<UsagePart> {
        KINDS
            .iter()
            .zip(&self.totals)
            .map(|(&kind, n)| UsagePart { kind, bytes: n.load(Relaxed) })
            .filter(|p| p.bytes > 0)
            .collect()
    }

    /// `kind`: üst klasörden gelen tür. Bir kez belirlenince altındaki her şey ona aittir.
    fn dir<'s>(&'s self, dir: PathBuf, kind: Option<UsageKind>, scope: &rayon::Scope<'s>) {
        if self.cancel.is_cancelled() {
            return;
        }
        // Okunamayan klasör atlanır; payı `Unmeasured` içinde görünür.
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if platform::is_link(&meta) {
                continue;
            }
            let path = entry.path();
            if meta.is_dir() {
                if platform::is_other_disk(&path, &meta) {
                    continue;
                }
                let kind = self.dir_kind(&path, &entry.file_name(), kind);
                scope.spawn(move |s| self.dir(path, kind, s));
            } else if meta.is_file() {
                let kind = kind.unwrap_or_else(|| self.file_kind(&path));
                self.totals[kind as usize].fetch_add(platform::disk_usage(&path, &meta), Relaxed);
            }
        }
    }

    fn dir_kind(&self, path: &Path, name: &OsStr, inherited: Option<UsageKind>) -> Option<UsageKind> {
        let name = name.to_string_lossy().to_lowercase();
        // Uygulama verisinin içinde kurulu programlar da olabilir.
        if inherited.is_some_and(|k| k != AppData) {
            return inherited;
        }
        let parent = path.parent();
        if parent == Some(self.mount) {
            if let Some(kind) = root_kind(&name) {
                return Some(kind);
            }
        }
        if let Ok(rel) = path.strip_prefix(self.home) {
            let rel = rel.to_string_lossy().replace('\\', "/").to_lowercase();
            if let Some(kind) = home_kind(&rel) {
                return Some(kind);
            }
        }
        if inherited.is_some() {
            return inherited;
        }
        match name.as_str() {
            "steamapps" | "epic games" | "riot games" | "xboxgames" | "gog games" | "gog galaxy" => {
                Some(Apps)
            }
            "node_modules" | ".git" | ".venv" | "venv" | "__pycache__" | ".gradle" => Some(Developer),
            "target" if path.with_file_name("Cargo.toml").is_file() => Some(Developer),
            _ => None,
        }
    }

    fn file_kind(&self, path: &Path) -> UsageKind {
        if cfg!(windows) && path.parent() == Some(self.mount) {
            let name = path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
            if ["pagefile.sys", "hiberfil.sys", "swapfile.sys"].contains(&name.as_str()) {
                return System;
            }
        }
        path.extension().map_or(Other, |e| extension_kind(&e.to_string_lossy().to_lowercase()))
    }
}

/// Diskin kökündeki klasörler.
fn root_kind(name: &str) -> Option<UsageKind> {
    if cfg!(windows) {
        return match name {
            "windows"
            | "windows.old"
            | "recovery"
            | "system volume information"
            | "$winreagent"
            | "boot"
            | "$windows.~bt"
            | "$windows.~ws"
            | "$sysreset" => Some(System),
            "program files" | "program files (x86)" | "programdata" | "windowsapps" => Some(Apps),
            "$recycle.bin" => Some(Trash),
            _ => None,
        };
    }
    match name {
        "usr" | "boot" | "etc" | "lib" | "lib32" | "lib64" | "bin" | "sbin" | "var" | "root" | "proc"
        | "sys" | "dev" | "run" => Some(System),
        "opt" | "snap" => Some(Apps),
        n if n.starts_with(".trash") => Some(Trash),
        _ => None,
    }
}

/// Ev klasörüne göre küçük harfli, `/` ayraçlı yol.
fn home_kind(rel: &str) -> Option<UsageKind> {
    match rel {
        "appdata" | ".config" | ".local" | ".cache" | ".var" | "snap" => Some(AppData),
        "appdata/local/programs" | "appdata/local/microsoft/windowsapps" | ".local/share/flatpak" => {
            Some(Apps)
        }
        ".local/share/trash" => Some(Trash),
        ".cargo" | ".rustup" | ".npm" | ".gradle" | ".m2" | ".nuget" | ".android" | ".docker" | ".vscode"
        | ".dotnet" | "go" => Some(Developer),
        _ if rel.starts_with('.') && !rel.contains('/') => Some(AppData),
        _ => None,
    }
}

fn extension_kind(ext: &str) -> UsageKind {
    match ext {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "heif" | "bmp" | "tif" | "tiff" | "svg"
        | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "orf" | "rw2" | "psd" | "avif" => Photos,
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "m4v" | "mpg" | "mpeg" | "flv" | "mts" | "m2ts"
        | "3gp" => Videos,
        "mp3" | "flac" | "wav" | "m4a" | "aac" | "ogg" | "opus" | "wma" | "aif" | "aiff" => Music,
        "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "odt" | "ods" | "odp" | "rtf" | "txt"
        | "md" | "csv" | "epub" | "mobi" | "pages" | "numbers" | "key" => Documents,
        "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "zst" | "bz2" | "tgz" | "iso" | "img" | "cab" => {
            Archives
        }
        "exe" | "msi" | "msix" | "appx" | "deb" | "rpm" | "appimage" | "flatpak" | "apk" | "dll" => Apps,
        _ => Other,
    }
}

/// Ölçülen toplamı diskin gerçek doluluğuyla eşler.
pub fn complete(mut parts: Vec<UsagePart>, used: u64) -> Vec<UsagePart> {
    let sum: u64 = parts.iter().map(|p| p.bytes).sum();
    if sum < used {
        parts.push(UsagePart { kind: Unmeasured, bytes: used - sum });
        return parts;
    }
    // Aynı dosyanın birden çok adı (hard link) en çok sistem klasöründedir; fazlası oradan düşülür.
    let mut excess = sum - used;
    for p in parts.iter_mut() {
        let cut = excess.min(p.bytes);
        p.bytes -= cut;
        excess -= cut;
    }
    parts.retain(|p| p.bytes > 0);
    parts
}
