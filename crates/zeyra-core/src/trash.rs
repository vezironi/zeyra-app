//! Sistem çöpü. Dosyaları yerinden oynatan tek modül budur.
use crate::model::Reason;
use crate::platform;
use crate::safety::reason_from_io;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use trash::{os_limited, TrashItem};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrashEntry {
    pub id: OsString,
    pub original_path: PathBuf,
    /// Unix saniyesi.
    pub deleted_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeQuota {
    /// Diskin değişmeyen kimliği; aynı disk farklı yazılsa da aynıdır.
    pub key: String,
    pub volume: String,
    /// Eski öğeler atılmadan çöpe girebilecek bayt.
    pub free: u64,
    /// `false`: bu diskte çöp kapalı, silinen dosya geri gelmez.
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoreError {
    Collision(PathBuf),
    Gone,
    /// Öğe çöpten çıktı ama bir program tuttuğu için bu geçici adda kaldı.
    /// Yeniden denemek işi tamamlar.
    Stranded(PathBuf),
    Other(String),
}

pub trait TrashBackend: Send + Sync {
    fn put(&self, path: &Path) -> Result<(), Reason>;
    fn list(&self) -> Result<Vec<TrashEntry>, Reason>;
    /// Özgün yerine döndürür; var olan dosyanın üzerine yazmaz.
    /// Kimlik, yol ve zamanın üçü de tutmuyorsa `Gone`.
    fn restore(&self, entry: &TrashEntry) -> Result<(), RestoreError>;
    /// Başka bir ada döndürür; var olan dosyanın üzerine yazmaz.
    fn restore_as(&self, entry: &TrashEntry, target: &Path) -> Result<(), RestoreError>;
    fn purge(&self, entry: &TrashEntry) -> Result<(), Reason>;
    /// Sınırı olmayan sistemlerde `None`.
    fn quota(&self, path: &Path) -> Option<VolumeQuota>;
}

type Job = Box<dyn FnOnce() + Send>;

/// Gerçek çöp. Kabuk ve COM çağrıları aynı anda birden çok iş parçacığından yapılınca yığın bozuluyordu
/// (`STATUS_HEAP_CORRUPTION`); bu yüzden süreçteki bütün örnekler tek bir işçiyi paylaşır.
pub struct SystemTrash {
    jobs: &'static Mutex<Sender<Job>>,
}

fn worker() -> &'static Mutex<Sender<Job>> {
    static JOBS: std::sync::OnceLock<Mutex<Sender<Job>>> = std::sync::OnceLock::new();
    JOBS.get_or_init(|| {
        let (jobs, rx) = channel::<Job>();
        // Bir iş paniklese de işçi yaşar; yoksa uygulama yeniden başlayana kadar çöp kullanılamazdı.
        std::thread::spawn(move || {
            rx.into_iter().for_each(|job| {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
            })
        });
        Mutex::new(jobs)
    })
}

impl Default for SystemTrash {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemTrash {
    pub fn new() -> Self {
        Self { jobs: worker() }
    }

    fn run<T: Send + 'static>(&self, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = channel();
        let job: Job = Box::new(move || {
            let _ = tx.send(f());
        });
        self.jobs.lock().unwrap_or_else(|e| e.into_inner()).send(job).ok()?;
        rx.recv().ok()
    }

    fn restore_item(&self, entry: &TrashEntry, target: Option<PathBuf>) -> Result<(), RestoreError> {
        let entry = entry.clone();
        self.run(move || {
            let item = find(&entry).map_err(|r| RestoreError::Other(format!("{r:?}")))?;
            let target = target.unwrap_or_else(|| entry.original_path.clone());
            let Some(parent) = target.parent() else {
                return Err(RestoreError::Other("invalid target".into()));
            };
            let staging = staging_path(&entry, parent);
            match item {
                Some(item) => restore_to(item, &staging, &target),
                // Önceki deneme öğeyi çöpten çıkarmış ama adını verememiş.
                None if cfg!(windows) && staging.symlink_metadata().is_ok() => finish(&staging, &target),
                None => Err(RestoreError::Gone),
            }
        })
        .unwrap_or_else(|| Err(RestoreError::Other("trash worker stopped".into())))
    }
}

/// Geri alınırken kullanılan geçici ad. Öğeden türetilir ki yarıda kalan geri alma,
/// uygulama yeniden açıldıktan sonra da bulunup tamamlanabilsin.
pub fn staging_path(entry: &TrashEntry, parent: &Path) -> PathBuf {
    let key = format!("{:?}|{:?}|{}", entry.id, entry.original_path, entry.deleted_at);
    let id = uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, key.as_bytes());
    parent.join(format!(".zeyra-{}", id.simple()))
}

fn restore_to(mut item: TrashItem, staging: &Path, target: &Path) -> Result<(), RestoreError> {
    let (Some(parent), Some(name)) = (target.parent(), target.file_name()) else {
        return Err(RestoreError::Other("invalid target".into()));
    };
    // `exists()` kopuk bağlantıyı görmez.
    if target.symlink_metadata().is_ok() {
        return Err(RestoreError::Collision(target.to_owned()));
    }
    std::fs::create_dir_all(parent).map_err(|e| RestoreError::Other(e.to_string()))?;
    if !platform::can_restore_to(&item.id, parent) {
        return Err(RestoreError::Other("the original folder is on another disk now".into()));
    }
    item.original_parent = parent.to_owned();
    item.name = name.to_owned();
    place(item, staging, target)
}

/// Kabuk, o anda oluşan bir dosyanın üzerine sormadan yazar. Bu yüzden öğe önce
/// benzersiz bir ada getirilir, sonra değiştirmeyi reddeden çağrıyla adlandırılır.
#[cfg(windows)]
fn place(mut item: TrashItem, staging: &Path, target: &Path) -> Result<(), RestoreError> {
    item.name = staging.file_name().unwrap_or_default().to_owned();
    os_limited::restore_all([item]).map_err(|e| RestoreError::Other(e.to_string()))?;
    finish(staging, target).or_else(|e| match e {
        // Hedef tam bu sırada oluştu. Öğe çöpten çıktığı için kopya adıyla verilir.
        RestoreError::Collision(_) => (1..=99)
            .map(|n| finish(staging, &numbered(target, n)))
            .find(|r| !matches!(r, Err(RestoreError::Collision(_))))
            .unwrap_or(Err(e)),
        e => Err(e),
    })
}

/// Geçici addaki öğeye asıl adını verir. Virüs tarayıcısı gibi programlar yeni dosyayı
/// kısa süre tutabilir; birkaç saniye beklenir.
#[cfg(windows)]
fn finish(staging: &Path, target: &Path) -> Result<(), RestoreError> {
    for attempt in 0..15 {
        match platform::rename_new(staging, target) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                return Err(RestoreError::Collision(target.to_owned()));
            }
            Err(_) if attempt < 14 => std::thread::sleep(std::time::Duration::from_millis(200)),
            Err(_) => {}
        }
    }
    Err(RestoreError::Stranded(staging.to_owned()))
}

/// Linux'ta geçici ad kullanılmaz.
#[cfg(not(windows))]
fn finish(staging: &Path, _target: &Path) -> Result<(), RestoreError> {
    Err(RestoreError::Stranded(staging.to_owned()))
}

/// Linux'ta kütüphane hedefi `create_new` ile ayırır; üzerine yazamaz.
#[cfg(not(windows))]
fn place(item: TrashItem, _staging: &Path, _target: &Path) -> Result<(), RestoreError> {
    os_limited::restore_all([item]).map_err(|e| match e {
        trash::Error::RestoreCollision { path, .. } => RestoreError::Collision(path),
        e => RestoreError::Other(e.to_string()),
    })
}

/// `a.txt` → `a (geri alınan).txt`, sonra `a (geri alınan 2).txt`. `label` arayüz dilindedir.
/// `a (geri alınan).txt` → `a (geri alınan) (2).txt`: hedefin adı zaten arayüz dilindedir; yalnızca
/// sayı eklenir (geri alma sürerken aynı adda dosya belirdiyse).
#[cfg(windows)]
fn numbered(path: &Path, n: u32) -> PathBuf {
    let mut name = path.file_stem().unwrap_or_default().to_owned();
    name.push(format!(" ({})", n + 1));
    if let Some(ext) = path.extension() {
        name.push(".");
        name.push(ext);
    }
    path.with_file_name(name)
}

/// Arayüz dili bilinmezse.
pub const DEFAULT_COPY_LABEL: &str = "geri alınan";

pub(crate) fn copy_name(path: &Path, n: u32, label: &str) -> PathBuf {
    let mut name = path.file_stem().unwrap_or_default().to_owned();
    name.push(if n == 1 { format!(" ({label})") } else { format!(" ({label} {n})") });
    if let Some(ext) = path.extension() {
        name.push(".");
        name.push(ext);
    }
    path.with_file_name(name)
}

fn to_entry(i: &TrashItem) -> TrashEntry {
    TrashEntry { original_path: i.original_path(), deleted_at: i.time_deleted, id: i.id.clone() }
}

/// Linux'ta kimlik yalnızca addır ve çöp boşalınca başka dosyaya geçebilir;
/// bu yüzden yol ve silinme zamanı da tutmalıdır.
fn find(entry: &TrashEntry) -> Result<Option<TrashItem>, Reason> {
    let items = os_limited::list().map_err(reason)?;
    Ok(items.into_iter().find(|i| {
        let e = to_entry(i);
        e.id == entry.id
            && e.original_path == entry.original_path
            && same_time(e.deleted_at, entry.deleted_at)
    }))
}

/// Linux çöpü yerel saati yazar; saat dilimi değişince aynı öğe çeyrek saatin katı kadar kayar.
fn same_time(a: i64, b: i64) -> bool {
    a == b || (cfg!(unix) && (a - b) % 900 == 0 && (a - b).abs() <= 26 * 3600)
}

fn reason(e: trash::Error) -> Reason {
    match e {
        trash::Error::Os { code, .. } => {
            platform::trash_reason(code).unwrap_or_else(|| Reason::Other(e.to_string()))
        }
        #[cfg(unix)]
        trash::Error::FileSystem { ref source, .. } => reason_from_io(source),
        trash::Error::CouldNotAccess { .. } => Reason::PermissionDenied,
        trash::Error::CanonicalizePath { .. } => Reason::Missing,
        e => Reason::Other(e.to_string()),
    }
}

fn stopped() -> Reason {
    Reason::Other("trash worker stopped".into())
}

impl TrashBackend for SystemTrash {
    fn put(&self, path: &Path) -> Result<(), Reason> {
        path.symlink_metadata().map_err(|e| reason_from_io(&e))?;
        // Windows çöpü baştaki boşluğu kırpar; öğe bir daha kendi adıyla bulunamaz.
        if cfg!(windows) && path.file_name().is_some_and(|n| n.to_string_lossy().starts_with(' ')) {
            return Err(Reason::TrashUnavailable);
        }
        let path = path.to_owned();
        self.run(move || {
            if !platform::trash_available(&path) {
                return Err(Reason::TrashUnavailable);
            }
            trash::delete(path).map_err(reason)
        })
        .unwrap_or_else(|| Err(stopped()))
    }

    fn list(&self) -> Result<Vec<TrashEntry>, Reason> {
        self.run(|| Ok(os_limited::list().map_err(reason)?.iter().map(to_entry).collect()))
            .unwrap_or_else(|| Err(stopped()))
    }

    fn restore(&self, entry: &TrashEntry) -> Result<(), RestoreError> {
        self.restore_item(entry, None)
    }

    fn restore_as(&self, entry: &TrashEntry, target: &Path) -> Result<(), RestoreError> {
        self.restore_item(entry, Some(target.to_owned()))
    }

    fn purge(&self, entry: &TrashEntry) -> Result<(), Reason> {
        let entry = entry.clone();
        self.run(move || match find(&entry)? {
            // İçine disk bağlanmış klasörü silmek o diski boşaltırdı.
            Some(item) if !platform::can_purge(&item.id) => Err(Reason::Protected),
            Some(item) => os_limited::purge_all([item]).map_err(reason),
            None => Err(Reason::Missing),
        })
        .unwrap_or_else(|| Err(stopped()))
    }

    fn quota(&self, path: &Path) -> Option<VolumeQuota> {
        let path = path.to_owned();
        self.run(move || platform::trash_quota(&path)).flatten()
    }
}

/// Windows kapasiteyi MB olarak saklar.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn free_quota(capacity_mb: u64, used: u64) -> u64 {
    (capacity_mb * 1024 * 1024).saturating_sub(used)
}

/// Testler için geçici klasöre taşıyan çöp. Kopyaları aynı çöpü paylaşır.
#[cfg(any(test, feature = "test-util"))]
#[derive(Clone)]
pub struct FakeTrash(std::sync::Arc<FakeInner>);

#[cfg(any(test, feature = "test-util"))]
type PutHook = Box<dyn Fn(&Path) + Send>;

#[cfg(any(test, feature = "test-util"))]
struct FakeInner {
    dir: tempfile::TempDir,
    entries: Mutex<Vec<TrashEntry>>,
    list_fails: std::sync::atomic::AtomicBool,
    failures: Mutex<std::collections::HashMap<PathBuf, Reason>>,
    quota: Mutex<Option<VolumeQuota>>,
    before_put: Mutex<Option<PutHook>>,
    crash_after_put: std::sync::atomic::AtomicBool,
    purge_fails: std::sync::atomic::AtomicBool,
}

#[cfg(any(test, feature = "test-util"))]
impl FakeTrash {
    /// `near` ile aynı diskte olmalı ki taşıma `rename` ile yapılabilsin.
    pub fn new(near: &Path) -> Self {
        Self(std::sync::Arc::new(FakeInner {
            dir: tempfile::tempdir_in(near).unwrap(),
            entries: Mutex::default(),
            list_fails: Default::default(),
            failures: Mutex::default(),
            quota: Mutex::default(),
            before_put: Mutex::default(),
            crash_after_put: Default::default(),
            purge_fails: Default::default(),
        }))
    }
    pub fn fail(&self, path: &Path, reason: Reason) {
        self.0.failures.lock().unwrap().insert(path.to_owned(), reason);
    }
    pub fn set_quota(&self, q: VolumeQuota) {
        *self.0.quota.lock().unwrap() = Some(q);
    }
    pub fn before_put(&self, f: impl Fn(&Path) + Send + 'static) {
        *self.0.before_put.lock().unwrap() = Some(Box::new(f));
    }
    /// Sıradaki `put` dosyayı taşır ve uygulama çökmüş gibi panikler.
    pub fn crash_after_put(&self) {
        self.0.crash_after_put.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    /// Kullanıcının belirli bir anda sildiği dosya.
    pub fn put_at(&self, path: &Path, deleted_at: i64) {
        self.put(path).unwrap();
        self.0.entries.lock().unwrap().last_mut().unwrap().deleted_at = deleted_at;
    }
    pub fn fail_next_purge(&self) {
        self.0.purge_fails.store(true, std::sync::atomic::Ordering::SeqCst);
    }
    /// Kullanıcının çöpü boşaltması; adlar (ve kimlikler) yeniden kullanılabilir olur.
    pub fn empty(&self) {
        for e in self.0.entries.lock().unwrap().drain(..) {
            std::fs::rename(self.stored(&e.id), self.0.dir.path().join(uuid::Uuid::new_v4().to_string()))
                .unwrap();
        }
    }
    pub fn set_list_fails(&self, on: bool) {
        self.0.list_fails.store(on, std::sync::atomic::Ordering::SeqCst);
    }
    fn stored(&self, id: &std::ffi::OsStr) -> PathBuf {
        self.0.dir.path().join(id)
    }
    fn take(&self, entry: &TrashEntry, target: Option<&Path>) -> Result<(), RestoreError> {
        let mut entries = self.0.entries.lock().unwrap();
        let i = entries.iter().position(|e| e == entry).ok_or(RestoreError::Gone)?;
        let to = target.unwrap_or(&entries[i].original_path).to_owned();
        if to.symlink_metadata().is_ok() {
            return Err(RestoreError::Collision(to));
        }
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::rename(self.stored(&entry.id), to).unwrap();
        entries.remove(i);
        Ok(())
    }
}

#[cfg(any(test, feature = "test-util"))]
impl TrashBackend for FakeTrash {
    fn put(&self, path: &Path) -> Result<(), Reason> {
        use std::sync::atomic::Ordering::SeqCst;
        if let Some(f) = &*self.0.before_put.lock().unwrap() {
            f(path);
        }
        if let Some(r) = self.0.failures.lock().unwrap().get(path) {
            return Err(r.clone());
        }
        // Linux çöpü gibi: kimlik addan gelir ve öğe gidince yeniden kullanılır.
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let id = (1..)
            .map(|n| OsString::from(if n == 1 { name.clone() } else { format!("{name}.{n}") }))
            .find(|id| !self.stored(id).exists())
            .unwrap();
        std::fs::rename(path, self.stored(&id)).map_err(|e| reason_from_io(&e))?;
        let deleted_at = crate::history::now();
        self.0.entries.lock().unwrap().push(TrashEntry { id, original_path: path.to_owned(), deleted_at });
        if self.0.crash_after_put.swap(false, SeqCst) {
            panic!("simulated crash");
        }
        Ok(())
    }
    fn list(&self) -> Result<Vec<TrashEntry>, Reason> {
        if self.0.list_fails.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(Reason::Other("list failed".into()));
        }
        Ok(self.0.entries.lock().unwrap().clone())
    }
    fn restore(&self, entry: &TrashEntry) -> Result<(), RestoreError> {
        self.take(entry, None)
    }
    fn restore_as(&self, entry: &TrashEntry, target: &Path) -> Result<(), RestoreError> {
        self.take(entry, Some(target))
    }
    fn purge(&self, entry: &TrashEntry) -> Result<(), Reason> {
        if self.0.purge_fails.swap(false, std::sync::atomic::Ordering::SeqCst) {
            return Err(Reason::InUse);
        }
        let mut entries = self.0.entries.lock().unwrap();
        let i = entries.iter().position(|e| e == entry).ok_or(Reason::Missing)?;
        std::fs::rename(self.stored(&entry.id), self.0.dir.path().join(uuid::Uuid::new_v4().to_string()))
            .unwrap();
        entries.remove(i);
        Ok(())
    }
    fn quota(&self, _path: &Path) -> Option<VolumeQuota> {
        self.0.quota.lock().unwrap().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quota() {
        const MB: u64 = 1024 * 1024;
        assert_eq!(free_quota(1000, 400 * MB), 600 * MB);
        assert_eq!(free_quota(1000, 1400 * MB), 0);
    }
}
