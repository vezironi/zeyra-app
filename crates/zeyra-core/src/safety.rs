//! Silinebilecek yolları sınırlayan kurallar. Bütün araçlar buradan geçer.
use crate::model::{Fingerprint, ItemKind, Reason, ScanItem};
use crate::platform;
use std::collections::HashMap;
use std::fs::{self, Metadata};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Component, Path, PathBuf, Prefix};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Tool {
    /// Yalnızca tanımlı kategoriler; uygulama verisinin içine girebilir.
    Cleanup,
    /// Kullanıcının serbestçe gezdiği araçlar; uygulama verisine dokunamaz.
    Browse,
}

#[derive(Debug, Clone)]
pub struct SafetyPolicy {
    pub system: Vec<PathBuf>,
    pub home: PathBuf,
    pub app_data: Vec<PathBuf>,
    pub user_roots: Vec<PathBuf>,
    /// Kurulu programların klasörleri; gezilerek seçilenlere kapalıdır.
    pub programs: Vec<PathBuf>,
    pub excluded: Vec<PathBuf>,
}

/// Ev klasöründeki ana klasörler: içleri kullanıcının, kendileri korunur.
pub(crate) const HOME_FOLDERS: [&str; 12] = [
    "Documents",
    "Pictures",
    "Desktop",
    "Downloads",
    "Music",
    "Videos",
    "Saved Games",
    "Contacts",
    "Favorites",
    "Links",
    "Searches",
    "3D Objects",
];

/// Karşılaştırılabilir yol: Windows'ta harf büyüklüğü ve `\\?\` öneki fark yaratmaz.
#[derive(Debug, PartialEq, Eq)]
struct Key(Vec<std::ffi::OsString>);

impl Key {
    fn new(path: &Path) -> Self {
        Key(path
            .components()
            .map(|c| match c {
                Component::Prefix(p) => match p.kind() {
                    Prefix::Disk(d) | Prefix::VerbatimDisk(d) => {
                        format!("{}:", (d as char).to_ascii_lowercase()).into()
                    }
                    Prefix::UNC(s, h) | Prefix::VerbatimUNC(s, h) => {
                        format!(r"\\{}\{}", s.to_string_lossy(), h.to_string_lossy()).to_lowercase().into()
                    }
                    _ => p.as_os_str().to_owned(),
                },
                c if cfg!(windows) => c.as_os_str().to_string_lossy().to_lowercase().into(),
                c => c.as_os_str().to_owned(),
            })
            .collect())
    }

    /// `self`, `other`'ın kendisi ya da içinde mi?
    fn within(&self, other: &Key) -> bool {
        !other.0.is_empty() && self.0.starts_with(&other.0)
    }
}

/// Politikadaki bir klasörün yazıldığı ve gerçekte gösterdiği hali.
fn keys(path: &Path) -> Vec<Key> {
    let mut out = vec![Key::new(path)];
    if let Ok(real) = dunce::canonicalize(path) {
        let real = Key::new(&real);
        if real != out[0] {
            out.push(real);
        }
    }
    out
}

impl SafetyPolicy {
    pub fn for_current_user(excluded: Vec<PathBuf>) -> Self {
        let home = dirs::home_dir().unwrap_or_default();
        let mut system = platform::system_dirs();
        // Anahtarlar hiçbir araçla silinmez.
        system.extend([home.join(".ssh"), home.join(".gnupg")]);
        let mut user_roots: Vec<PathBuf> = [
            dirs::document_dir(),
            dirs::picture_dir(),
            dirs::desktop_dir(),
            dirs::download_dir(),
            dirs::audio_dir(),
            dirs::video_dir(),
        ]
        .into_iter()
        .flatten()
        .collect();
        user_roots.extend(HOME_FOLDERS.map(|n| home.join(n)));
        user_roots.extend(
            ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
                .iter()
                .filter_map(std::env::var_os)
                .map(PathBuf::from),
        );
        // Bozuk kayıt diskin tamamını ya da ev klasörünü gösterebilir; o zaman her şey kilitlenirdi.
        let programs = platform::installed_locations()
            .into_iter()
            .filter(|p| p.is_absolute() && p.components().count() > 2)
            .filter(|p| !std::iter::once(&home).chain(&user_roots).any(|d| Key::new(d).within(&Key::new(p))))
            .collect();
        Self { system, app_data: platform::app_data_dirs(&home), home, user_roots, programs, excluded }
    }

    /// `path` bu araçla silinebilir mi?
    pub fn check(&self, path: &Path, tool: Tool) -> Result<(), Reason> {
        self.checker().check(path, tool)
    }

    /// Çok yol denetlenecekse korunan klasörleri her seferinde yeniden çözmemek için.
    pub fn checker(&self) -> Checker {
        let all = |dirs: &[PathBuf]| dirs.iter().map(|d| keys(d)).collect();
        Checker {
            system: all(&self.system),
            home_known: self.home.is_absolute(),
            home: keys(&self.home),
            app_data: all(&self.app_data),
            user_roots: all(&self.user_roots),
            programs: all(&self.programs),
            excluded: all(&self.excluded),
        }
    }
}

/// Korunan yerleri çözülmüş politika. Her yerin birden çok yazılışı olabilir.
pub struct Checker {
    system: Vec<Vec<Key>>,
    home_known: bool,
    home: Vec<Key>,
    app_data: Vec<Vec<Key>>,
    user_roots: Vec<Vec<Key>>,
    programs: Vec<Vec<Key>>,
    excluded: Vec<Vec<Key>>,
}

impl Checker {
    pub fn check(&self, path: &Path, tool: Tool) -> Result<(), Reason> {
        if !path.is_absolute() || path.components().any(|c| c == Component::ParentDir) {
            return Err(Reason::Protected);
        }
        // Ev klasörü bilinmiyorsa neyin korunacağı da bilinmez.
        if path.file_name().is_none() || !self.home_known {
            return Err(Reason::Protected);
        }
        let meta = fs::symlink_metadata(path).map_err(|e| reason_from_io(&e))?;
        if platform::is_link(&meta) {
            return Err(Reason::Protected);
        }
        // Son parça bağlantı değil; çözmek kısa adı (PROGRA~1) ve sondaki noktayı düzeltir.
        let real = dunce::canonicalize(path).map_err(|e| reason_from_io(&e))?;
        if platform::contains_mount(&real) {
            return Err(Reason::Protected);
        }
        let target = Key::new(&real);
        if tool == Tool::Browse
            && (platform::is_system_file(&meta) || self.home.iter().any(|h| is_setting(h, &target)))
        {
            return Err(Reason::Protected);
        }

        // Yolun kendisi veya üstü: silinirse korunan klasör de gider.
        let contains = |dir: &[Key]| dir.iter().any(|k| k.within(&target));
        let inside = |dir: &[Key]| dir.iter().any(|k| target.within(k));
        // Ev klasörü bir sistem klasörünün içinde olabilir (/var/home).
        let inside_system = |dir: &[Key]| {
            dir.iter().any(|k| {
                target.within(k) && !self.home.iter().any(|h| h != k && h.within(k) && target.within(h))
            })
        };

        let blocked = contains(&self.home)
            || self.user_roots.iter().any(|d| contains(d))
            || self.app_data.iter().any(|d| contains(d) || (tool == Tool::Browse && inside(d)))
            || (tool == Tool::Browse && self.programs.iter().any(|d| contains(d) || inside(d)))
            || self.system.iter().any(|d| contains(d) || inside_system(d))
            || self.excluded.iter().any(|d| contains(d) || inside(d));
        if blocked {
            Err(Reason::Protected)
        } else {
            Ok(())
        }
    }
}

/// Ev klasörünün hemen altındaki ayar dosyası veya klasörü ya da onun içi:
/// `.ad` ve Windows'un kullanıcı kaydı (`NTUSER.DAT`).
fn is_setting(home: &Key, target: &Key) -> bool {
    let name = target.0.get(home.0.len()).filter(|_| target.within(home)).map(|n| n.to_string_lossy());
    name.is_some_and(|n| n.starts_with('.') || (cfg!(windows) && n.starts_with("ntuser.")))
}

pub(crate) fn reason_from_io(e: &io::Error) -> Reason {
    match e.kind() {
        io::ErrorKind::NotFound => Reason::Missing,
        io::ErrorKind::PermissionDenied => Reason::PermissionDenied,
        _ => Reason::Other(e.to_string()),
    }
}

/// `root`'u ve altındakileri bağlantı izlemeden gezer. Okunamayan alt öğelerin sayısını döner.
/// `visit` `false` dönerse o klasörün içine girilmez.
pub fn walk_tree(root: &Path, visit: &mut dyn FnMut(&Path, &Metadata) -> bool) -> io::Result<u64> {
    let mut unreadable = 0;
    let meta = fs::symlink_metadata(root)?;
    if !(visit(root, &meta) && meta.is_dir() && !platform::is_link(&meta)) {
        return Ok(0);
    }
    // Yollar saklanır, açık klasörler değil: geniş ağaçta açık dosya sınırına takılmayalım.
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            // Kök okunamıyorsa hata, alt öğe okunamıyorsa sayaç.
            Err(e) if dir == root => return Err(e),
            Err(_) => {
                unreadable += 1;
                continue;
            }
        };
        for entry in entries {
            let Ok((path, meta)) = entry.and_then(|e| Ok((e.path(), e.metadata()?))) else {
                unreadable += 1;
                continue;
            };
            if visit(&path, &meta) && meta.is_dir() && !platform::is_link(&meta) {
                stack.push(path);
            }
        }
    }
    Ok(unreadable)
}

pub fn fingerprint(path: &Path) -> io::Result<Fingerprint> {
    fingerprint_until(path, &|| false)
}

/// `stop` doğru olunca `ErrorKind::Interrupted` ile biter.
pub(crate) fn fingerprint_until(path: &Path, stop: &dyn Fn() -> bool) -> io::Result<Fingerprint> {
    let mut fp = Fingerprint {
        kind: ItemKind::File,
        bytes: 0,
        apparent: 0,
        files: 0,
        unreadable: 0,
        cloud_only: 0,
        digest: 0,
    };
    let mut links: HashMap<(u64, u64), (u64, u64, u64)> = HashMap::new(); // ad sayısı, görülen, boyut
    if fs::symlink_metadata(path)?.is_dir() {
        fp.kind = ItemKind::Dir;
    }
    let unreadable = walk_tree(path, &mut |p, meta| {
        // Klasör tarihleri katılmaz: Windows bunları dizin listesinde gecikmeli
        // günceller ve değişmemiş klasör değişmiş görünür.
        if meta.is_file() {
            let mut h = DefaultHasher::new();
            (p.strip_prefix(path).unwrap_or(p), meta.len(), meta.modified().ok()).hash(&mut h);
            fp.digest = fp.digest.wrapping_add(h.finish());
            fp.cloud_only += u64::from(platform::is_cloud_only(meta));
            fp.files += 1;
            fp.apparent += meta.len();
            let usage = platform::disk_usage(p, meta);
            match platform::hard_link(p, meta) {
                Some(l) => links.entry(l.id).or_insert((l.links, 0, usage)).1 += 1,
                None => fp.bytes += usage,
            }
        }
        !stop()
    })?;
    fp.unreadable = unreadable;
    if stop() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    fp.bytes +=
        links.values().filter(|(total, seen, _)| seen >= total).map(|(_, _, usage)| usage).sum::<u64>();
    Ok(fp)
}

/// Silmeden hemen önceki son denetim.
pub fn revalidate(item: &ScanItem, policy: &SafetyPolicy) -> Result<(), Reason> {
    policy.check(&item.path, item.tool)?;
    let now = fingerprint(&item.path).map_err(|e| reason_from_io(&e))?;
    if now == item.fingerprint {
        Ok(())
    } else {
        Err(Reason::Changed)
    }
}

/// Üst klasördeki bağlantıları çözer; yolun kendisi artık var olmayabilir.
pub(crate) fn resolve(path: &Path) -> PathBuf {
    match (path.parent().map(dunce::canonicalize), path.file_name()) {
        (Some(Ok(parent)), Some(name)) => parent.join(name),
        _ => path.to_owned(),
    }
}

pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    Key::new(a) == Key::new(b)
}
