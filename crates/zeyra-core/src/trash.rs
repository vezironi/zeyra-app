//! Sistem çöpü. Dosyaları yerinden oynatan tek modül budur.
use crate::model::Reason;
use crate::platform;
use crate::safety::reason_from_io;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use trash::{os_limited, TrashItem};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashEntry {
    pub id: OsString,
    pub original_path: PathBuf,
    /// Unix saniyesi.
    pub deleted_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VolumeQuota {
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
    Other(String),
}

pub trait TrashBackend: Send + Sync {
    fn put(&self, path: &Path) -> Result<(), Reason>;
    fn list(&self) -> Result<Vec<TrashEntry>, Reason>;
    /// Özgün yerine döndürür; var olan dosyanın üzerine yazmaz.
    fn restore(&self, id: &OsStr) -> Result<(), RestoreError>;
    /// Başka bir ada döndürür; var olan dosyanın üzerine yazmaz.
    fn restore_as(&self, id: &OsStr, target: &Path) -> Result<(), RestoreError>;
    fn purge(&self, id: &OsStr) -> Result<(), Reason>;
    /// Sınırı olmayan sistemlerde `None`.
    fn quota(&self, path: &Path) -> Option<VolumeQuota>;
}

type Job = Box<dyn FnOnce() + Send>;

/// Gerçek çöp. COM tek iş parçacığına bağlı olduğu için bütün çağrılar aynı yerde çalışır.
pub struct SystemTrash {
    jobs: Mutex<Sender<Job>>,
}

impl Default for SystemTrash {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemTrash {
    pub fn new() -> Self {
        let (jobs, rx) = channel::<Job>();
        std::thread::spawn(move || rx.into_iter().for_each(|job| job()));
        Self { jobs: Mutex::new(jobs) }
    }

    fn run<T: Send + 'static>(&self, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = channel();
        let job: Job = Box::new(move || {
            let _ = tx.send(f());
        });
        self.jobs.lock().unwrap_or_else(|e| e.into_inner()).send(job).ok()?;
        rx.recv().ok()
    }

    fn restore_item(&self, id: &OsStr, target: Option<PathBuf>) -> Result<(), RestoreError> {
        let id = id.to_owned();
        self.run(move || {
            let mut item =
                find(&id).map_err(|r| RestoreError::Other(format!("{r:?}")))?.ok_or(RestoreError::Gone)?;
            if let Some(target) = target {
                let (Some(parent), Some(name)) = (target.parent(), target.file_name()) else {
                    return Err(RestoreError::Other("invalid target".into()));
                };
                item.original_parent = parent.to_owned();
                item.name = name.to_owned();
            }
            let path = item.original_path();
            // `exists()` kopuk bağlantıyı görmez.
            if path.symlink_metadata().is_ok() {
                return Err(RestoreError::Collision(path));
            }
            std::fs::create_dir_all(&item.original_parent).map_err(|e| RestoreError::Other(e.to_string()))?;
            os_limited::restore_all([item]).map_err(|e| match e {
                trash::Error::RestoreCollision { path, .. } => RestoreError::Collision(path),
                e => RestoreError::Other(e.to_string()),
            })
        })
        .unwrap_or_else(|| Err(RestoreError::Other("trash worker stopped".into())))
    }
}

fn find(id: &OsStr) -> Result<Option<TrashItem>, Reason> {
    Ok(os_limited::list().map_err(reason)?.into_iter().find(|i| i.id == id))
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
        if !platform::trash_available(path) {
            return Err(Reason::TrashUnavailable);
        }
        let path = path.to_owned();
        self.run(move || trash::delete(path).map_err(reason)).unwrap_or_else(|| Err(stopped()))
    }

    fn list(&self) -> Result<Vec<TrashEntry>, Reason> {
        self.run(|| {
            let items = os_limited::list().map_err(reason)?;
            Ok(items
                .into_iter()
                .map(|i| TrashEntry {
                    original_path: i.original_path(),
                    deleted_at: i.time_deleted,
                    id: i.id,
                })
                .collect())
        })
        .unwrap_or_else(|| Err(stopped()))
    }

    fn restore(&self, id: &OsStr) -> Result<(), RestoreError> {
        self.restore_item(id, None)
    }

    fn restore_as(&self, id: &OsStr, target: &Path) -> Result<(), RestoreError> {
        self.restore_item(id, Some(target.to_owned()))
    }

    fn purge(&self, id: &OsStr) -> Result<(), Reason> {
        let id = id.to_owned();
        self.run(move || match find(&id)? {
            Some(item) => os_limited::purge_all([item]).map_err(reason),
            None => Err(Reason::Missing),
        })
        .unwrap_or_else(|| Err(stopped()))
    }

    fn quota(&self, path: &Path) -> Option<VolumeQuota> {
        platform::trash_quota(path)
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
    next: std::sync::atomic::AtomicU64,
    failures: Mutex<std::collections::HashMap<PathBuf, Reason>>,
    quota: Mutex<Option<VolumeQuota>>,
    before_put: Mutex<Option<PutHook>>,
    crash_after_put: std::sync::atomic::AtomicBool,
}

#[cfg(any(test, feature = "test-util"))]
impl FakeTrash {
    /// `near` ile aynı diskte olmalı ki taşıma `rename` ile yapılabilsin.
    pub fn new(near: &Path) -> Self {
        Self(std::sync::Arc::new(FakeInner {
            dir: tempfile::tempdir_in(near).unwrap(),
            entries: Mutex::default(),
            next: Default::default(),
            failures: Mutex::default(),
            quota: Mutex::default(),
            before_put: Mutex::default(),
            crash_after_put: Default::default(),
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
    /// Kullanıcının çöpü boşaltması.
    pub fn empty(&self) {
        self.0.entries.lock().unwrap().clear();
    }
    fn stored(&self, id: &OsStr) -> PathBuf {
        self.0.dir.path().join(id)
    }
    fn take(&self, id: &OsStr, target: Option<&Path>) -> Result<(), RestoreError> {
        let mut entries = self.0.entries.lock().unwrap();
        let i = entries.iter().position(|e| e.id == id).ok_or(RestoreError::Gone)?;
        let to = target.unwrap_or(&entries[i].original_path).to_owned();
        if to.symlink_metadata().is_ok() {
            return Err(RestoreError::Collision(to));
        }
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::rename(self.stored(id), to).unwrap();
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
        let id = OsString::from(self.0.next.fetch_add(1, SeqCst).to_string());
        std::fs::rename(path, self.stored(&id)).map_err(|e| reason_from_io(&e))?;
        let deleted_at = crate::history::now();
        self.0.entries.lock().unwrap().push(TrashEntry { id, original_path: path.to_owned(), deleted_at });
        if self.0.crash_after_put.swap(false, SeqCst) {
            panic!("simulated crash");
        }
        Ok(())
    }
    fn list(&self) -> Result<Vec<TrashEntry>, Reason> {
        Ok(self.0.entries.lock().unwrap().clone())
    }
    fn restore(&self, id: &OsStr) -> Result<(), RestoreError> {
        self.take(id, None)
    }
    fn restore_as(&self, id: &OsStr, target: &Path) -> Result<(), RestoreError> {
        self.take(id, Some(target))
    }
    fn purge(&self, id: &OsStr) -> Result<(), Reason> {
        let mut entries = self.0.entries.lock().unwrap();
        let i = entries.iter().position(|e| e.id == id).ok_or(Reason::Missing)?;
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
