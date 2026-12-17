//! apt ve dnf'nin indirdiği paketler. Çöpe gitmez; yönetici izniyle paket yöneticisi siler.
use crate::error::CoreError;
use crate::model::{Category, Fingerprint, ItemKind, Safety, ScanItem};
use crate::platform;
use crate::safety::{walk_tree, Tool};
use crate::scan::{Rule, ScanContext};
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PkgManager {
    Apt,
    Dnf,
}

impl PkgManager {
    pub fn detect() -> Option<Self> {
        let has = |p: &str| cfg!(target_os = "linux") && Path::new(p).is_file();
        if !has("/usr/bin/pkexec") {
            None
        } else if has("/usr/bin/apt-get") {
            Some(Self::Apt)
        } else if has("/usr/bin/dnf") {
            Some(Self::Dnf)
        } else {
            None
        }
    }

    /// Çalıştırılabilecek tek komut; hiçbir parçası dışarıdan gelmez.
    pub fn clean_argv(&self) -> &'static [&'static str] {
        match self {
            Self::Apt => &["pkexec", "/usr/bin/apt-get", "clean"],
            Self::Dnf => &["pkexec", "/usr/bin/dnf", "clean", "packages"],
        }
    }
}

type Runner = Box<dyn Fn(&[&str]) -> io::Result<i32> + Send + Sync>;

pub struct PkgCache {
    manager: PkgManager,
    dirs: Vec<PathBuf>,
    run: Runner,
}

impl PkgCache {
    pub fn new(
        manager: PkgManager,
        dirs: Vec<PathBuf>,
        run: impl Fn(&[&str]) -> io::Result<i32> + Send + Sync + 'static,
    ) -> Self {
        Self { manager, dirs, run: Box::new(run) }
    }

    /// Bu bilgisayarın paket önbelleği; desteklenen yönetici veya `pkexec` yoksa `None`.
    pub fn system() -> Option<Self> {
        let manager = PkgManager::detect()?;
        let dirs: &[&str] = match manager {
            PkgManager::Apt => &["/var/cache/apt/archives"],
            PkgManager::Dnf => &["/var/cache/dnf", "/var/cache/libdnf5"],
        };
        Some(Self::new(manager, dirs.iter().map(PathBuf::from).collect(), |argv| {
            let status = std::process::Command::new(argv[0]).args(&argv[1..]).status()?;
            Ok(status.code().unwrap_or(-1))
        }))
    }

    /// (diskte kaplanan, dosya boyutu, dosya sayısı)
    fn measure(&self) -> (u64, u64, u64) {
        let ext = match self.manager {
            PkgManager::Apt => "deb",
            PkgManager::Dnf => "rpm",
        };
        let mut sum = (0, 0, 0);
        for dir in &self.dirs {
            let _ = walk_tree(dir, &mut |p, meta| {
                if meta.is_file() && p.extension().is_some_and(|e| e == ext) {
                    sum = (sum.0 + platform::disk_usage(p, meta), sum.1 + meta.len(), sum.2 + 1);
                }
                true
            });
        }
        sum
    }

    pub fn item(&self) -> Option<ScanItem> {
        let (bytes, apparent, files) = self.measure();
        (bytes > 0).then(|| ScanItem {
            id: uuid::Uuid::new_v4().to_string(),
            category: Category::SystemPackageCache,
            tool: Tool::Cleanup,
            safety: Safety::Review,
            label: match self.manager {
                PkgManager::Apt => "apt".into(),
                PkgManager::Dnf => "dnf".into(),
            },
            path: self.dirs[0].clone(),
            fingerprint: Fingerprint {
                kind: ItemKind::Dir,
                bytes,
                apparent,
                files,
                unreadable: 0,
                cloud_only: 0,
                digest: 0,
            },
            group: None,
            owner: None,
            blocked_by: None,
            reversible: false,
        })
    }

    /// Komutu çalıştırır ve gerçekten açılan yeri döner.
    pub fn clean(&self) -> Result<u64, CoreError> {
        let before = self.measure().0;
        match (self.run)(self.manager.clean_argv())? {
            0 => Ok(before.saturating_sub(self.measure().0)),
            // pkexec: kullanıcı parola penceresini kapattı.
            126 => Err(CoreError::Cancelled),
            code => Err(CoreError::Io(format!("package manager exited with {code}"))),
        }
    }
}

pub struct SystemPackages;

impl Rule for SystemPackages {
    fn category(&self) -> Category {
        Category::SystemPackageCache
    }
    fn scan(&self, _cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError> {
        Ok(PkgCache::system().and_then(|c| c.item()).into_iter().collect())
    }
}
