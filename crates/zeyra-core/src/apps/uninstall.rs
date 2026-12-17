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
        // ".exe" ile biten her aday (ardından boşluk ya da son); klasör adında ".exe" geçebilir
        // ("araç.exe kurulum\u.exe"). Var olan ilk program seçilir; hiçbiri yoksa ilk aday.
        let lower = s.to_ascii_lowercase();
        let ends: Vec<usize> = lower
            .match_indices(".exe")
            .map(|(i, _)| i + 4)
            // Ardından harf ya da rakam gelmeyen ".exe" ("u.exe /S", "u.exe/S"); "a.exempt" değil.
            .filter(|&e| s[e..].chars().next().is_none_or(|c| !c.is_alphanumeric()))
            .collect();
        let end =
            ends.iter().copied().find(|&e| Path::new(s[..e].trim()).is_file()).or(ends.first().copied())?;
        (&s[..end], &s[end..])
    };
    let program = PathBuf::from(program.trim());
    program.is_absolute().then(|| (program, rest.trim().to_owned()))
}

/// Yalnızca düz bir dosya adı; `..`, sürücü kökü veya klasör içeren ad System32'den çıkabilir.
fn system32(name: &str) -> Option<PathBuf> {
    let plain = !name.is_empty() && !name.contains(['\\', '/', ':']) && name != "." && name != "..";
    if !plain {
        return None;
    }
    let root = std::env::var_os("SystemRoot")?;
    let p = Path::new(&root).join("System32").join(name);
    p.is_file().then_some(p)
}

/// Kaldırma bitince (hata ya da panikle de) kilidi bırakır.
struct Running<'a>(&'a std::sync::Mutex<Option<String>>);
impl Drop for Running<'_> {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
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

    /// Kaynak numarasıyla; okunamayan kaynak atlanır ve numarası `failed`a girer.
    fn all_apps(&self) -> (Vec<(usize, AppRecord)>, Vec<usize>) {
        let mut all = Vec::new();
        let mut failed = Vec::new();
        for (n, source) in self.app_sources.iter().enumerate() {
            match source.list() {
                Some(list) => all.extend(list.into_iter().map(|r| (n, r))),
                None => failed.push(n),
            }
        }
        all.sort_by(|(_, a), (_, b)| {
            a.entry.name.to_lowercase().cmp(&b.entry.name.to_lowercase()).then(a.entry.id.cmp(&b.entry.id))
        });
        (all, failed)
    }

    /// Ada göre; kaldırma yalnızca bu listedeki uygulamalara yapılır. Kaldırıcısı başlatılmış ve
    /// artık listede olmayan uygulamalar burada da hatırlanır: ekran kapanmış olabilir.
    pub fn apps(&self) -> Vec<AppEntry> {
        let (all, failed) = self.all_apps();
        let gone: Vec<AppRecord> = lock(&self.pending_uninstalls)
            .iter()
            .filter(|(n, r)| !failed.contains(n) && !all.iter().any(|(_, x)| x.entry.id == r.entry.id))
            .map(|(_, r)| r.clone())
            .collect();
        for r in gone {
            self.remember_removed(&r);
        }
        let entries = all.iter().map(|(_, r)| r.entry.clone()).collect();
        *lock(&self.app_listing) = all;
        // Güncellenen uygulamanın simgesi değişmiş olabilir; liste yeniden okununca simgeler de.
        lock(&self.icon_cache).clear();
        entries
    }

    fn listed_app(&self, id: &str) -> Result<(usize, AppRecord), CoreError> {
        lock(&self.app_listing).iter().find(|(_, r)| r.entry.id == id).cloned().ok_or(CoreError::ItemChanged)
    }

    pub fn removal_plan(&self, id: &str) -> Result<RemovalPlan, CoreError> {
        let (_, r) = self.listed_app(id)?;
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
        let (source, r) = self.listed_app(id)?;
        if let Some(b) = self.removal_plan(id)?.blocked_by {
            return Err(CoreError::Blocked(b));
        }
        // Aynı anda iki kaldırıcı: paket yöneticileri kilitlenir, Windows kaldırıcıları birbirini bozar.
        let _running = {
            let mut slot = lock(&self.uninstalling);
            if let Some(name) = slot.as_ref() {
                return Err(CoreError::Busy(name.clone()));
            }
            *slot = Some(r.entry.name.clone());
            Running(&self.uninstalling)
        };
        // Kaldırıcı hemen kapanıp işini sonra bitirebilir; sonuç ekran kapansa da anlaşılsın.
        {
            let mut pending = lock(&self.pending_uninstalls);
            pending.retain(|(_, x)| x.entry.id != r.entry.id);
            pending.push((source, r.clone()));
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

    /// Kaldırıcısı başlatılmış uygulama hâlâ kurulu mu. Yalnızca geldiği kaynak okunur; okunamazsa
    /// "kurulu" sayılır. Gittiyse uygulama kalıntılar için hatırlanır.
    pub fn still_installed(&self, id: &str) -> bool {
        let Some((n, r)) = lock(&self.pending_uninstalls).iter().find(|(_, r)| r.entry.id == id).cloned()
        else {
            return lock(&self.app_listing).iter().any(|(_, r)| r.entry.id == id);
        };
        match self.app_sources[n].list() {
            None => true,
            Some(list) if list.iter().any(|x| x.entry.id == id) => true,
            Some(_) => {
                self.remember_removed(&r);
                false
            }
        }
    }

    fn remember_removed(&self, r: &AppRecord) {
        let id = &r.entry.id;
        let mut removed = self.removed_apps();
        if !removed.iter().any(|x| x.id == *id) {
            removed.push(Removed {
                name: r.entry.name.clone(),
                publisher: r.entry.publisher.clone(),
                id: id.clone(),
                family: r.family.clone(),
                install_location: r.install_location.clone(),
                removed_at: now(),
            });
            self.save_removed(&removed);
        }
        lock(&self.pending_uninstalls).retain(|(_, x)| x.entry.id != *id);
        lock(&self.app_listing).retain(|(_, x)| x.entry.id != *id);
    }

    /// Yazılamazsa yalnızca kalıntılar sonra önerilmez.
    /// Önce yanındaki geçici dosyaya yazılır, sonra yerine konur: yarıda kalan yazım listeyi bozmaz.
    pub(crate) fn save_removed(&self, removed: &[Removed]) {
        let Ok(json) = serde_json::to_vec_pretty(removed) else { return };
        let tmp = self.removed_path.with_extension("json.tmp");
        let written = (|| {
            use std::io::Write;
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(&json)?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&tmp, &self.removed_path)
        })();
        if written.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }

    /// Bütün kaynaklar okunabildiyse kurulu uygulamalar; biri bile okunamadıysa `None`.
    pub(crate) fn installed_apps(&self) -> Option<Vec<AppRecord>> {
        let (all, failed) = self.all_apps();
        failed.is_empty().then(|| all.into_iter().map(|(_, r)| r).collect())
    }

    /// Zeyra ile kaldırılan uygulamalar; dosya yoksa veya okunamıyorsa boş.
    pub fn removed_apps(&self) -> Vec<Removed> {
        std::fs::read(&self.removed_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
}
