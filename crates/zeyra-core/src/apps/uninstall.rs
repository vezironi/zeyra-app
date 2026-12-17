//! Kaldırıcıyı kabuksuz başlatır ve uygulamanın gerçekten gidip gitmediğini kayıttan anlar.
use super::linux::{plan_removal, removal_command, RemovalPlan, Runner};
use super::{AppEntry, AppKind, AppRecord, AppSource, Removed, Uninstall};
use crate::app::{lock, App};
use crate::error::CoreError;
use crate::history::now;
use std::path::{Path, PathBuf};

/// Kaldırıcının argümanları.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Args {
    /// Windows'ta kayıttaki komut satırının devamı, olduğu gibi (`raw_arg`).
    Raw(String),
    /// Ayrı argümanlar.
    List(Vec<String>),
}

/// Programı başlatır ve kapanmasını bekler.
pub trait Launcher: Send + Sync {
    fn run(&self, program: &Path, args: Args) -> Result<(), CoreError>;
}

pub struct SystemLauncher;
impl Launcher for SystemLauncher {
    fn run(&self, program: &Path, args: Args) -> Result<(), CoreError> {
        let mut cmd = std::process::Command::new(program);
        match args {
            #[cfg(windows)]
            Args::Raw(raw) => {
                use std::os::windows::process::CommandExt;
                if !raw.is_empty() {
                    cmd.raw_arg(raw);
                }
            }
            #[cfg(not(windows))]
            Args::Raw(_) => return Err(CoreError::NotAllowed),
            Args::List(list) => {
                cmd.args(list);
            }
        }
        cmd.status().map(|_| ()).map_err(|e| CoreError::Io(e.to_string()))
    }
}

/// Kayıttaki komut satırını program ve ham argümanlara ayırır. Program göreliyse `None`.
pub fn split_command(s: &str) -> Option<(PathBuf, String)> {
    let s = s.trim();
    let (program, rest) = if let Some(quoted) = s.strip_prefix('"') {
        let end = quoted.find('"')?;
        (&quoted[..end], &quoted[end + 1..])
    } else {
        let end = s.to_ascii_lowercase().find(".exe")? + 4;
        (&s[..end], &s[end..])
    };
    let program = PathBuf::from(program.trim());
    program.is_absolute().then(|| (program, rest.trim().to_owned()))
}

fn system32(name: &str) -> Option<PathBuf> {
    let root = std::env::var_os("SystemRoot")?;
    let p = Path::new(&root).join("System32").join(name);
    p.is_file().then_some(p)
}

/// Komut satırındaki ilk `{GUID}`.
fn product_code(s: &str) -> Option<String> {
    let start = s.find('{')?;
    let code = s.get(start..start + 38)?;
    (code.ends_with('}') && code[1..37].chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
        .then(|| code.to_owned())
}

impl App {
    pub fn with_apps(mut self, sources: Vec<Box<dyn AppSource>>) -> Self {
        self.app_sources = sources;
        self
    }

    pub fn with_launcher(mut self, launcher: Box<dyn Launcher>) -> Self {
        self.launcher = launcher;
        self
    }

    pub fn with_runner(mut self, runner: Box<dyn Runner>) -> Self {
        self.runner = runner;
        self
    }

    fn all_apps(&self) -> Vec<AppRecord> {
        let mut all: Vec<_> = self.app_sources.iter().flat_map(|s| s.list()).collect();
        all.sort_by(|a, b| {
            a.entry.name.to_lowercase().cmp(&b.entry.name.to_lowercase()).then(a.entry.id.cmp(&b.entry.id))
        });
        all
    }

    /// Ada göre; kaldırma yalnızca bu listedeki uygulamalara yapılır.
    pub fn apps(&self) -> Vec<AppEntry> {
        let all = self.all_apps();
        let entries = all.iter().map(|r| r.entry.clone()).collect();
        *lock(&self.app_listing) = all;
        entries
    }

    fn listed_app(&self, id: &str) -> Result<AppRecord, CoreError> {
        lock(&self.app_listing).iter().find(|r| r.entry.id == id).cloned().ok_or(CoreError::ItemChanged)
    }

    pub fn removal_plan(&self, id: &str) -> Result<RemovalPlan, CoreError> {
        let r = self.listed_app(id)?;
        match r.entry.kind {
            AppKind::Apt | AppKind::Dnf | AppKind::Flatpak | AppKind::Snap => plan_removal(&*self.runner, &r),
            AppKind::Desktop | AppKind::Store => {
                Ok(RemovalPlan { removes: vec![r.entry.name], blocked_by: None })
            }
        }
    }

    /// Kaldırıcıyı başlatır ve kapanmasını bekler. Bazı kaldırıcılar hemen kapanır;
    /// uygulamanın gidip gitmediğini `still_installed` söyler.
    pub fn uninstall(&self, id: &str) -> Result<(), CoreError> {
        let r = self.listed_app(id)?;
        if let Some(b) = self.removal_plan(id)?.blocked_by {
            return Err(CoreError::Blocked(b));
        }
        let msi = |code: &str| -> Result<(), CoreError> {
            let program = system32("msiexec.exe").ok_or(CoreError::NotAllowed)?;
            self.launcher.run(&program, Args::Raw(format!("/x {code}")))
        };
        match &r.uninstall {
            Uninstall::Msi(code) => msi(code),
            Uninstall::Command(line) => {
                // Göreli program yalnızca System32'deyse; msiexec her zaman kaldırma kipinde.
                let (program, args) = split_command(line)
                    .or_else(|| {
                        let (name, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
                        Some((system32(name)?, rest.trim().to_owned()))
                    })
                    .ok_or(CoreError::NotAllowed)?;
                let is_msiexec = program.file_name().is_some_and(|n| n.eq_ignore_ascii_case("msiexec.exe"));
                if is_msiexec {
                    return msi(&product_code(&args).ok_or(CoreError::NotAllowed)?);
                }
                self.launcher.run(&program, Args::Raw(args))
            }
            #[cfg(windows)]
            Uninstall::Store(full) => super::store::remove_store(full),
            #[cfg(not(windows))]
            Uninstall::Store(_) => Err(CoreError::NotAllowed),
            Uninstall::Package(_) => {
                let (program, args) = removal_command(&r).ok_or(CoreError::NotAllowed)?;
                self.launcher.run(Path::new(&program), Args::List(args))
            }
        }
    }

    /// Kayıt hâlâ duruyor mu. Gittiyse uygulama kalıntılar için hatırlanır.
    pub fn still_installed(&self, id: &str) -> bool {
        let Ok(r) = self.listed_app(id) else { return false };
        if self.app_sources.iter().any(|s| s.list().iter().any(|x| x.entry.id == id)) {
            return true;
        }
        let mut removed = self.removed_apps();
        if !removed.iter().any(|x| x.id == id) {
            removed.push(Removed {
                name: r.entry.name.clone(),
                publisher: r.entry.publisher.clone(),
                id: id.to_owned(),
                family: r.family.clone(),
                install_location: r.install_location.clone(),
                removed_at: now(),
            });
            // Yazılamazsa yalnızca kalıntılar sonra önerilmez.
            if let Ok(json) = serde_json::to_vec_pretty(&removed) {
                let _ = std::fs::write(&self.removed_path, json);
            }
        }
        lock(&self.app_listing).retain(|x| x.entry.id != id);
        false
    }

    /// Zeyra ile kaldırılan uygulamalar; dosya yoksa veya okunamıyorsa boş.
    pub fn removed_apps(&self) -> Vec<Removed> {
        std::fs::read(&self.removed_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
}
