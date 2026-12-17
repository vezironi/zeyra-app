//! Windows başlangıç öğeleri. Açık/kapalı yalnızca Görev Yöneticisi'nin işaretiyle değişir
//! (`Explorer\StartupApproved`); Run değeri ve kısayol yerinde kalır.
use super::{StartupBackend, StartupItem, StartupSource};
use crate::error::CoreError;
use crate::icons::IconSource;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use windows_registry::{Key, Type, CURRENT_USER, LOCAL_MACHINE};

const BASE: &str = r"Software\Microsoft\Windows\CurrentVersion";
const BASE32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion";

pub struct WinStartup {
    /// HKCU altındaki `CurrentVersion` yolu; testte geçici bir anahtar.
    pub user_base: String,
    /// Bütün kullanıcıların öğeleri (HKLM ve ortak klasör) okunsun mu.
    pub machine: bool,
    pub user_folder: PathBuf,
    pub common_folder: Option<PathBuf>,
}

impl WinStartup {
    pub fn current() -> Self {
        let folder = |var: &str, rest: &str| std::env::var_os(var).map(|v| PathBuf::from(v).join(rest));
        Self {
            user_base: BASE.into(),
            machine: true,
            user_folder: folder("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Startup")
                .unwrap_or_default(),
            common_folder: folder("PROGRAMDATA", r"Microsoft\Windows\Start Menu\Programs\StartUp"),
        }
    }
}

/// İşaret yoksa açık; ilk bayt tek sayıysa kapalı.
fn enabled(root: &Key, base: &str, sub: &str, name: &str) -> bool {
    root.open(format!(r"{base}\Explorer\StartupApproved\{sub}"))
        .and_then(|k| k.get_bytes(name))
        .map_or(true, |b| b.first().is_none_or(|x| x % 2 == 0))
}

struct Place<'a> {
    prefix: &'static str,
    root: &'a Key,
    base: &'a str,
    sub: &'static str,
    source: StartupSource,
    can_toggle: bool,
}

impl Place<'_> {
    fn item(&self, name: String, label: String, command: String, icon: Option<IconSource>) -> StartupItem {
        StartupItem {
            icon,
            id: format!("{}:{name}", self.prefix),
            enabled: enabled(self.root, self.base, self.sub, &name),
            name: label,
            command,
            source: self.source,
            can_toggle: self.can_toggle,
        }
    }

    fn run(&self, key_base: &str) -> Vec<StartupItem> {
        let Ok(key) = self.root.open(format!(r"{key_base}\Run")) else { return vec![] };
        let Ok(values) = key.values() else { return vec![] };
        values
            // Adsız varsayılan değer Windows'ta çalıştırılmaz; öğe değildir.
            .filter(|(name, _)| !name.is_empty())
            .filter_map(|(name, v)| String::try_from(v).ok().map(|cmd| (name, cmd)))
            .map(|(name, cmd)| {
                // Komuttaki program; ortam değişkeni ve tırnak açılır.
                let icon = crate::apps::uninstall::split_command(&expand_env(&cmd))
                    .map(|(path, _)| IconSource::File { path, index: 0 });
                self.item(name.clone(), name, cmd, icon)
            })
            .collect()
    }

    fn folder(&self, dir: &PathBuf) -> Vec<StartupItem> {
        let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
        rd.flatten()
            // Klasörler ve klasöre giden bağlantılar (junction) başlangıçta çalışmaz.
            .filter(|e| e.file_type().is_ok_and(|t| !t.is_dir()) && !e.path().is_dir())
            // UTF-16 olarak okunamayan ad bozuk bir kimlik verir; işaret yanlış ada yazılırdı.
            // Öğe görünür ama açılıp kapatılamaz.
            .map(|e| {
                let raw = e.file_name();
                (raw.to_string_lossy().into_owned(), raw.to_str().is_some())
            })
            .filter(|(n, _)| !n.eq_ignore_ascii_case("desktop.ini"))
            .map(|(n, readable)| {
                let label =
                    std::path::Path::new(&n).file_stem().map_or(n.clone(), |s| s.to_string_lossy().into());
                let icon = Some(IconSource::File { path: dir.join(&n), index: 0 });
                let item = self.item(n.clone(), label, n, icon);
                StartupItem { can_toggle: item.can_toggle && readable, ..item }
            })
            .collect()
    }
}

/// Kapalı işareti: `03 00 00 00` + şimdiki FILETIME. Açık: `02` + 11 sıfır.
fn mark(enabled: bool) -> [u8; 12] {
    let mut v = [0u8; 12];
    if enabled {
        v[0] = 2;
    } else {
        v[0] = 3;
        let since_1601 = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() / 100)
            + 11_644_473_600 * 10_000_000;
        v[4..].copy_from_slice(&(since_1601 as u64).to_le_bytes());
    }
    v
}

impl StartupBackend for WinStartup {
    fn list(&self) -> Vec<StartupItem> {
        let user = |prefix, sub, source| Place {
            prefix,
            root: CURRENT_USER,
            base: &self.user_base,
            sub,
            source,
            can_toggle: true,
        };
        let mut out = user("hkcu-run", "Run", StartupSource::UserRegistry).run(&self.user_base);
        out.extend(user("hkcu-folder", "StartupFolder", StartupSource::UserFolder).folder(&self.user_folder));
        if self.machine {
            let machine = |prefix, sub, source| Place {
                prefix,
                root: LOCAL_MACHINE,
                base: BASE,
                sub,
                source,
                can_toggle: false,
            };
            out.extend(machine("hklm-run", "Run", StartupSource::MachineRegistry).run(BASE));
            out.extend(machine("hklm-run32", "Run32", StartupSource::MachineRegistry).run(BASE32));
            if let Some(dir) = &self.common_folder {
                out.extend(
                    machine("common-folder", "StartupFolder", StartupSource::CommonFolder).folder(dir),
                );
            }
        }
        out
    }

    fn set(&self, item: &StartupItem, on: bool) -> Result<(), CoreError> {
        let (sub, name) = if let Some(n) = item.id.strip_prefix("hkcu-run:") {
            ("Run", n)
        } else if let Some(n) = item.id.strip_prefix("hkcu-folder:") {
            ("StartupFolder", n)
        } else {
            return Err(CoreError::NotAllowed);
        };
        let io = |e: windows_registry::Result<()>| e.map_err(|e| CoreError::Io(e.to_string()));
        let key = CURRENT_USER
            .create(format!(r"{}\Explorer\StartupApproved\{sub}", self.user_base))
            .map_err(|e| CoreError::Io(e.to_string()))?;
        io(key.set_bytes(name, Type::Bytes, &mark(on)))
    }
}

/// `%Ad%` ortam değişkenlerini açar.
fn expand_env(s: &str) -> String {
    let mut out = s.to_owned();
    if out.contains('%') {
        for (k, v) in std::env::vars() {
            out = out.replace(&format!("%{k}%"), &v);
        }
    }
    out
}
