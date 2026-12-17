//! Bir diski bir kez gezip dizinini çıkarır: neyle dolu olduğu, klasör ağacı ve
//! kullanıcının büyükçe dosyaları. Dosya içeriği okunmaz; yalnızca yer, uzantı ve
//! dizin listesindeki boyut kullanılır.
use crate::platform;
use crate::safety::{walk_tree, HOME_FOLDERS};
use crate::scan::CancelToken;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};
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
    /// Okunan dosya sayısı; eski önbellekte yoktur.
    #[serde(default)]
    #[ts(type = "number")]
    pub files: u64,
}

/// Kopya ve büyük dosya listelerine girebilecek en küçük dosya.
pub const MIN_FILE: u64 = 1 << 20;

/// Kullanıcının kendi dosyası; program, sistem ve geliştirici klasörlerinin dışında.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRec {
    pub path: PathBuf,
    pub len: u64,
    pub modified: Option<SystemTime>,
    pub kind: UsageKind,
    /// Bir yazılım projesinin içinde; oradaki kopyalar kasıtlıdır.
    pub in_project: bool,
    /// Gizli bir klasörün içinde.
    pub hidden: bool,
}

pub type DirId = u32;

#[derive(Debug)]
struct Node {
    name: OsString,
    parent: DirId,
    /// Klasörün doğrudan içindeki dosyalar; gezi bitince altındakiler de eklenir.
    bytes: u64,
    dirs: std::ops::Range<DirId>,
    /// Kendisi ya da altındaki bir klasör kurulu program veya oyun kitaplığı.
    programs: bool,
    /// Kendisi okunamadı.
    unreadable: bool,
}

/// Klasör ağacı. Kök, diskin kendisidir ve kimliği 0'dır.
#[derive(Debug)]
pub struct Tree {
    nodes: Vec<Node>,
}

impl Tree {
    pub fn dirs(&self, id: DirId) -> impl Iterator<Item = DirId> {
        self.nodes[id as usize].dirs.clone()
    }
    pub fn name(&self, id: DirId) -> &OsStr {
        &self.nodes[id as usize].name
    }
    pub fn bytes(&self, id: DirId) -> u64 {
        self.nodes[id as usize].bytes
    }
    pub fn holds_programs(&self, id: DirId) -> bool {
        self.nodes[id as usize].programs
    }
    pub fn unreadable(&self, id: DirId) -> bool {
        self.nodes[id as usize].unreadable
    }
    pub fn parent(&self, id: DirId) -> Option<DirId> {
        (id != 0).then(|| self.nodes[id as usize].parent)
    }
    pub fn contains(&self, id: DirId) -> bool {
        (id as usize) < self.nodes.len()
    }
    /// Kökten klasöre kadar kimlikler.
    pub fn trail(&self, id: DirId) -> Vec<DirId> {
        let mut out = vec![id];
        while let Some(p) = self.parent(out[out.len() - 1]) {
            out.push(p);
        }
        out.reverse();
        out
    }
    pub fn path(&self, id: DirId) -> PathBuf {
        self.trail(id).into_iter().map(|d| self.name(d)).collect()
    }
    /// Yolu içeren en derin klasör ve bunun yolun tam kendisi olup olmadığı.
    /// Yol bu diskte değilse `None`.
    pub fn find(&self, path: &Path) -> Option<(DirId, bool)> {
        let names = path.strip_prefix(self.name(0)).ok()?.iter();
        let mut at = 0;
        for name in names {
            match self.dirs(at).find(|&d| self.name(d) == name) {
                Some(d) => at = d,
                None => return Some((at, false)),
            }
        }
        Some((at, true))
    }
    /// Geri gelen yerin boyutunu üst klasörlere ekler.
    pub fn grow(&mut self, id: DirId, bytes: u64) {
        for d in self.trail(id) {
            self.nodes[d as usize].bytes += bytes;
        }
    }
    /// Çöpe giden yerin boyutunu üst klasörlerden düşer.
    pub fn shrink(&mut self, id: DirId, bytes: u64) {
        for d in self.trail(id) {
            let n = &mut self.nodes[d as usize].bytes;
            *n = n.saturating_sub(bytes);
        }
    }
}

#[derive(Debug)]
pub struct DiskIndex {
    pub parts: Vec<UsagePart>,
    /// Gezide okunan bütün dosyalar (listelere girmeyenler de).
    pub files_read: u64,
    pub tree: Tree,
    pub files: Vec<FileRec>,
}

struct OnDrop<F: Fn()>(F);
impl<F: Fn()> Drop for OnDrop<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

/// Üst klasörlerden miras kalan durum.
#[derive(Clone, Copy, Default)]
struct Place {
    in_project: bool,
    hidden: bool,
}

struct Walk<'a> {
    mount: &'a Path,
    home: &'a Path,
    cancel: &'a CancelToken,
    totals: [AtomicU64; KINDS.len()],
    files_read: AtomicU64,
    nodes: Mutex<Vec<Node>>,
    files: Mutex<Vec<FileRec>>,
    main_folders: Vec<PathBuf>,
}

/// `mount` diskini gezer. İptalde `None`. `progress` yarım saniyede bir ara sonucu ve o ana dek
/// okunan dosya sayısını alır.
pub fn index_disk(
    mount: &Path,
    home: &Path,
    cancel: &CancelToken,
    progress: &(dyn Fn(Vec<UsagePart>, u64) + Sync),
) -> Option<DiskIndex> {
    let root = Node {
        name: mount.as_os_str().to_owned(),
        parent: 0,
        bytes: 0,
        dirs: 0..0,
        programs: false,
        unreadable: false,
    };
    let walk = Walk {
        mount,
        home,
        cancel,
        totals: Default::default(),
        files_read: AtomicU64::new(0),
        nodes: Mutex::new(vec![root]),
        files: Mutex::default(),
        main_folders: main_folders(home),
    };
    let done = AtomicBool::new(false);
    // Bilgisayar kullanılabilir kalsın diye çekirdeklerin yarısı.
    let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(2, 8));
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().ok()?;
    std::thread::scope(|s| {
        let reporter = s.spawn(|| {
            while !done.load(Relaxed) {
                std::thread::park_timeout(Duration::from_millis(500));
                if !done.load(Relaxed) {
                    progress(walk.parts(), walk.files_read.load(Relaxed));
                }
            }
        });
        // Gezi paniklese bile raporlayan durmalı; yoksa beklenir ve ölçüm kilitli kalır.
        let _stop = OnDrop(|| {
            done.store(true, Relaxed);
            reporter.thread().unpark();
        });
        pool.scope(|s| walk.dir(0, mount.to_path_buf(), None, Place::default(), s));
    });
    if cancel.is_cancelled() {
        return None;
    }
    let parts = walk.parts();
    let files_read = walk.files_read.load(Relaxed);
    let mut nodes = walk.nodes.into_inner().ok()?;
    // Alt klasörün kimliği üstününkinden büyüktür; sondan başa tek geçiş yeter.
    for i in (1..nodes.len()).rev() {
        let (parent, bytes) = (nodes[i].parent, nodes[i].bytes);
        nodes[parent as usize].bytes += bytes;
        nodes[parent as usize].programs |= nodes[i].programs;
    }
    Some(DiskIndex { parts, files_read, tree: Tree { nodes }, files: walk.files.into_inner().ok()? })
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
    fn dir<'s>(
        &'s self,
        id: DirId,
        dir: PathBuf,
        kind: Option<UsageKind>,
        place: Place,
        scope: &rayon::Scope<'s>,
    ) {
        if self.cancel.is_cancelled() {
            return;
        }
        // Okunamayan klasör atlanır; payı `Unmeasured` içinde görünür.
        let Ok(entries) = std::fs::read_dir(&dir) else {
            lock(&self.nodes)[id as usize].unreadable = true;
            return;
        };
        let mut files = Vec::new();
        let mut dirs = Vec::new();
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if platform::is_link(&meta) {
                continue;
            }
            if meta.is_file() {
                files.push((entry.path(), meta));
            } else if meta.is_dir() && !platform::is_other_disk(&entry.path(), &meta) {
                dirs.push((entry.file_name(), platform::is_hidden(&meta)));
            }
        }
        let kind = kind.or_else(|| self.is_portable_program(&dir, &files, &dirs).then_some(Apps));

        // Proje işareti bulunan klasörün bütün altı projedir.
        let in_project = place.in_project
            || (!self.is_top_folder(&dir)
                && (dirs.iter().any(|(d, _)| d == ".git")
                    || files.iter().any(|(p, _)| p.file_name().is_some_and(is_project_file))));
        let place = Place { in_project, ..place };

        let mut own = 0;
        let mut kept = Vec::new();
        for (path, meta) in files {
            let file_kind = kind.unwrap_or_else(|| self.file_kind(&path));
            let bytes = platform::disk_usage(&path, &meta);
            own += bytes;
            self.totals[file_kind as usize].fetch_add(bytes, Relaxed);
            self.files_read.fetch_add(1, Relaxed);
            if kind.is_none()
                && file_kind != System
                && meta.len() >= MIN_FILE
                && !platform::is_cloud_only(&meta)
            {
                kept.push(FileRec {
                    path,
                    len: meta.len(),
                    modified: meta.modified().ok(),
                    kind: file_kind,
                    in_project,
                    hidden: place.hidden,
                });
            }
        }
        if !kept.is_empty() {
            lock(&self.files).append(&mut kept);
        }
        let first = {
            let mut nodes = lock(&self.nodes);
            let first = nodes.len() as DirId;
            nodes[id as usize].bytes = own;
            nodes[id as usize].dirs = first..first + dirs.len() as DirId;
            nodes.extend(dirs.iter().map(|(name, _)| Node {
                name: name.clone(),
                parent: id,
                bytes: 0,
                dirs: 0..0,
                // Derleme çıktısındaki `AppData` benzeri adlar bir şey anlatmaz.
                programs: kind != Some(Developer) && is_program_dir(&dir.join(name)),
                unreadable: false,
            }));
            first
        };
        for (child, (name, hidden)) in (first..).zip(dirs) {
            let hidden = place.hidden || hidden || name.to_string_lossy().starts_with('.');
            let place = Place { hidden, ..place };
            let path = dir.join(&name);
            let kind = self.dir_kind(&path, &name, kind);
            scope.spawn(move |s| self.dir(child, path, kind, place, s));
        }
    }

    /// Disk kökü, ev klasörü veya İndirilenler gibi bir ana klasör mü?
    fn is_top_folder(&self, dir: &Path) -> bool {
        dir == self.mount || dir == self.home || self.main_folders.iter().any(|m| m == dir)
    }

    /// Kurulum gerektirmeyen program. İndirilenler gibi
    /// kullanıcının ana klasörleri öyle görünse de program değildir.
    fn is_portable_program(
        &self,
        dir: &Path,
        files: &[(PathBuf, std::fs::Metadata)],
        dirs: &[(OsString, bool)],
    ) -> bool {
        !self.is_top_folder(dir)
            && looks_like_program(
                files.iter().filter_map(|f| f.0.file_name()),
                dirs.iter().map(|d| d.0.as_os_str()),
            )
    }

    fn dir_kind(&self, path: &Path, name: &OsStr, inherited: Option<UsageKind>) -> Option<UsageKind> {
        let name = name.to_string_lossy().to_lowercase();
        // Uygulama verisinin içinde kurulu programlar da olabilir.
        if inherited.is_some_and(|k| k != AppData) {
            return inherited;
        }
        let parent = path.parent();
        if parent == Some(self.mount) {
            // Fedora Atomic: ev klasörü /var/home altındadır.
            if let Some(kind) = root_kind(&name).filter(|_| !self.home.starts_with(path)) {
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
            _ if is_program_dir(path) && name != "appdata" => Some(Apps),
            "appdata" if cfg!(windows) => Some(AppData),
            "node_modules" | ".git" | ".venv" | "venv" | "__pycache__" | ".gradle" => Some(Developer),
            "target" if path.with_file_name("Cargo.toml").is_file() => Some(Developer),
            _ => None,
        }
    }

    fn file_kind(&self, path: &Path) -> UsageKind {
        if path.parent() == Some(self.mount) && is_system_file(path) {
            return System;
        }
        path.extension().map_or(Other, |e| extension_kind(&e.to_string_lossy().to_lowercase()))
    }
}

fn is_project_file(name: &OsStr) -> bool {
    [
        "package.json",
        "Cargo.toml",
        "pyproject.toml",
        "composer.json",
        "go.mod",
        "pubspec.yaml",
        "pom.xml",
        "build.gradle",
        "fxmanifest.lua",
        "requirements.txt",
        "CMakeLists.txt",
        ".git",
    ]
    .iter()
    .any(|p| name == *p)
        || Path::new(name)
            .extension()
            .is_some_and(|e| ["sln", "csproj", "vcxproj", "uproject", "xcodeproj"].iter().any(|x| e == *x))
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Kurulu program, oyun, sistem veya kullanıcı profili alanı mı? Oradan tek tek silmek
/// programı bozar; kaldırma Uygulamalar'ın işidir.
pub fn in_program_area(mount: &Path, home: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(mount) else { return true };
    let names: Vec<String> = rel.iter().map(|n| n.to_string_lossy().to_lowercase()).collect();
    let Some(first) = names.first() else { return true };
    // Profil klasörlerinin kendisi; içindeki dosyalar seçilebilir.
    let profiles = if cfg!(windows) { "users" } else { "home" };
    if (names.len() == 1 && is_system_file(path)) || (names.len() <= 2 && first == profiles) {
        return true;
    }
    if root_kind(first).is_some()
        && !(home.starts_with(mount.join(rel.iter().next().unwrap_or_default())) && path.starts_with(home))
    {
        return true;
    }
    path.ancestors().take(names.len()).any(is_program_dir)
}

/// Adından tanınan kurulu program alanı, hangi diskte ve derinlikte olursa olsun.
fn is_program_dir(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    if PROGRAM_DIRS.contains(&name.as_str()) {
        return true;
    }
    // "windows" adı projelerde de geçer (Flutter); gerçek kurulumda System32 vardır.
    cfg!(windows)
        && (["program files", "program files (x86)", "appdata"].contains(&name.as_str())
            || (name == "windows" && path.join("System32").is_dir()))
}

/// Geliştirici klasörü: içindeki program dosyaları derleme çıktısıdır, yeniden üretilir.
fn is_build_output(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default();
    ["node_modules", "target", ".git", "venv", ".venv", "bin", "obj"].iter().any(|n| name == *n)
}

/// Klasörün şu anki halinde kurulu program alanı var mı? Dizin eskimiş olabilir.
pub fn holds_program_dir(path: &Path) -> bool {
    let mut found = false;
    let _ = walk_tree(path, &mut |p, meta| {
        found |= meta.is_dir() && is_program_dir(p);
        !found && meta.is_dir() && !is_build_output(p)
    });
    found
}

/// Klasörde, derleme çıktısı dışında, kurulum gerektirmeyen bir program var mı?
pub fn holds_portable_program(path: &Path) -> bool {
    let mut names: HashMap<PathBuf, (Vec<OsString>, Vec<OsString>)> = HashMap::new();
    let _ = walk_tree(path, &mut |p, meta| {
        if let (Some(dir), Some(name)) = (p.parent(), p.file_name()) {
            let entry = names.entry(dir.to_owned()).or_default();
            if meta.is_dir() { &mut entry.1 } else { &mut entry.0 }.push(name.to_owned());
        }
        !is_build_output(p)
    });
    names.values().any(|(files, dirs)| {
        looks_like_program(files.iter().map(OsString::as_os_str), dirs.iter().map(OsString::as_os_str))
    })
}

/// `.exe` ile yanında onun kitaplığı, veri dosyası veya veri klasörü.
fn looks_like_program<'a>(
    files: impl Iterator<Item = &'a OsStr>,
    dirs: impl Iterator<Item = &'a OsStr>,
) -> bool {
    let files: Vec<String> = files.map(|f| f.to_string_lossy().to_lowercase()).collect();
    let programs: Vec<&str> = files.iter().filter_map(|f| f.strip_suffix(".exe")).collect();
    if !cfg!(windows) || programs.is_empty() {
        return false;
    }
    files.iter().any(|f| f.ends_with(".dll") || f.ends_with(".pak"))
        || dirs.map(|d| d.to_string_lossy().to_lowercase()).any(|d| {
            programs.contains(&d.as_str())
                || ["engine", "binaries", "content", "bin", "data"].contains(&d.as_str())
        })
}

fn main_folders(home: &Path) -> Vec<PathBuf> {
    let known = [
        dirs::document_dir(),
        dirs::picture_dir(),
        dirs::desktop_dir(),
        dirs::download_dir(),
        dirs::audio_dir(),
        dirs::video_dir(),
    ];
    HOME_FOLDERS.iter().map(|n| home.join(n)).chain(known.into_iter().flatten()).collect()
}

/// Diskin kökündeki sanal bellek ve uyku dosyaları.
fn is_system_file(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    cfg!(windows) && ["pagefile.sys", "hiberfil.sys", "swapfile.sys"].contains(&name.as_str())
}

const PROGRAM_DIRS: [&str; 22] = [
    "steamapps",
    "epic games",
    "riot games",
    "xboxgames",
    "gog games",
    "gog galaxy",
    "ea games",
    "origin games",
    "ubisoft",
    "ubisoft game launcher",
    "battle.net",
    "rockstar games",
    "windowsapps",
    "wpsystem",
    "msys64",
    "cygwin64",
    "scoop",
    "anaconda3",
    "miniconda3",
    "xampp",
    "wamp64",
    "inetpub",
];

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

pub(crate) fn extension_kind(ext: &str) -> UsageKind {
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
