//! XDG otomatik başlatma (`.desktop`). Kullanıcı dosyası aynı adlı sistem dosyasını örter;
//! sistem öğesi kullanıcı klasörüne yazılan kopyayla kapatılır, sistem dosyasına dokunulmaz.
use super::{StartupBackend, StartupItem, StartupSource};
use crate::error::CoreError;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const PREFIX: &str = "autostart:";
const SECTION: &str = "[Desktop Entry]";

pub struct Autostart {
    pub user: PathBuf,
    /// Önce gelen kazanır.
    pub system: Vec<PathBuf>,
}

impl Autostart {
    /// `XDG_CONFIG_HOME` ve `XDG_CONFIG_DIRS`'e göre.
    pub fn current() -> Option<Self> {
        let home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| dirs::home_dir().map(|h| h.join(".config")))?;
        let system =
            std::env::var("XDG_CONFIG_DIRS").ok().filter(|s| !s.is_empty()).unwrap_or("/etc/xdg".into());
        Some(Self {
            user: home.join("autostart"),
            system: system
                .split(':')
                // Göreli girdi çalışma klasörüne göre okunurdu.
                .filter(|s| Path::new(s).is_absolute())
                .map(|s| Path::new(s).join("autostart"))
                .collect(),
        })
    }

    /// Aynı adlı ilk sistem dosyası; kullanıcının kısa "gizle" dosyası eksiklerini buradan alır.
    fn system_file(&self, name: &str) -> Option<PathBuf> {
        self.system.iter().map(|d| d.join(name)).find(|p| p.is_file())
    }

    /// Dosya adına göre: kullanıcınınki önce, sonra ilk sistem klasöründeki.
    fn files(&self) -> BTreeMap<String, (PathBuf, StartupSource)> {
        let mut out = BTreeMap::new();
        for dir in self.system.iter().rev() {
            for p in desktop_files(dir) {
                out.insert(file_name(&p), (p, StartupSource::SystemAutostart));
            }
        }
        for p in desktop_files(&self.user) {
            out.insert(file_name(&p), (p, StartupSource::UserAutostart));
        }
        out
    }
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn desktop_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(dir) else { return vec![] };
    rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "desktop")).collect()
}

fn is_link(p: &Path) -> bool {
    fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink())
}

/// `[Desktop Entry]` bölümündeki anahtarlar; bölüm yoksa `None`.
fn entry(text: &str) -> Option<BTreeMap<String, String>> {
    let mut inside = false;
    let mut found = false;
    let mut keys = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == SECTION;
            found |= inside;
        } else if inside && !line.starts_with('#') {
            if let Some((k, v)) = line.split_once('=') {
                keys.entry(k.trim().to_owned()).or_insert_with(|| v.trim().to_owned());
            }
        }
    }
    found.then_some(keys)
}

/// `fallback`: aynı adlı sistem dosyası. Kullanıcı dosyası yalnızca `Hidden=true` içerse de
/// öğe kaybolmaz; ad ve komut sistem dosyasından gelir, kullanıcınınkiler önce gelir.
fn item(name: &str, path: &Path, source: StartupSource, fallback: Option<PathBuf>) -> Option<StartupItem> {
    let mut keys = entry(&fs::read_to_string(path).ok()?)?;
    if let Some(base) = fallback.and_then(|f| fs::read_to_string(f).ok()).and_then(|t| entry(&t)) {
        for (k, v) in base {
            keys.entry(k).or_insert(v);
        }
    }
    let command = keys.get("Exec")?.clone();
    let off = |k: &str, v: &str| keys.get(k).is_some_and(|x| x.eq_ignore_ascii_case(v));
    Some(StartupItem {
        id: format!("{PREFIX}{name}"),
        name: keys.get("Name").cloned().unwrap_or_else(|| name.trim_end_matches(".desktop").to_owned()),
        command,
        source,
        enabled: !off("Hidden", "true") && !off("X-GNOME-Autostart-enabled", "false"),
        // UTF-8 olmayan ad kimlikte bozulur; yazım başka bir dosyaya giderdi.
        can_toggle: !is_link(path) && path.file_name().and_then(|n| n.to_str()).is_some(),
        icon: keys
            .get("Icon")
            .and_then(|n| crate::icons::find_named(n, &crate::icons::icon_roots()))
            .map(crate::icons::IconSource::Image),
    })
}

/// İlk `[Desktop Entry]` bölümünde anahtarı değiştirir; yoksa bölümün son dolu satırından sonra ekler.
/// Diğer satırlara, sıralarına ve satır sonlarına (CRLF) dokunulmaz. Dosyada ikinci bir
/// `[Desktop Entry]` bölümü varsa ona dokunulmaz; masaüstleri ilkini okur.
fn set_key(text: &str, key: &str, value: &str, only_if_present: bool) -> String {
    let crlf = text.contains("\r\n");
    let end = if crlf { "\r" } else { "" };
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let mut inside = false;
    let mut seen = false;
    let mut last = None;
    for (n, line) in lines.iter_mut().enumerate() {
        let t = line.trim();
        if t.starts_with('[') {
            if inside {
                break;
            }
            inside = t == SECTION && !seen;
            if inside {
                seen = true;
                last = Some(n);
            }
            continue;
        }
        if !inside {
            continue;
        }
        if t.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            let own = if line.ends_with('\r') { "\r" } else { "" };
            *line = format!("{key}={value}{own}");
            return lines.join("\n");
        }
        if !t.is_empty() {
            last = Some(n);
        }
    }
    if !only_if_present {
        if let Some(n) = last {
            if n + 1 == lines.len() {
                // Son satır sonsuz: araya girilen satır son olur, önceki satıra satır sonu eklenir.
                lines[n].push_str(end);
                lines.push(format!("{key}={value}"));
            } else {
                lines.insert(n + 1, format!("{key}={value}{end}"));
            }
        }
    }
    lines.join("\n")
}

impl StartupBackend for Autostart {
    fn list(&self) -> Vec<StartupItem> {
        self.files()
            .into_iter()
            .filter_map(|(name, (path, source))| {
                let fallback =
                    (source == StartupSource::UserAutostart).then(|| self.system_file(&name)).flatten();
                item(&name, &path, source, fallback)
            })
            .collect()
    }

    fn set(&self, it: &StartupItem, enabled: bool) -> Result<(), CoreError> {
        let name = it.id.strip_prefix(PREFIX).ok_or(CoreError::NotAllowed)?;
        // Ev klasörü bulunamadıysa çalışma klasörüne yazılmasın.
        if !self.user.is_absolute() || name.contains(['/', '\\']) || !name.ends_with(".desktop") {
            return Err(CoreError::NotAllowed);
        }
        let target = self.user.join(name);
        let source = match self.files().remove(name) {
            Some((p, _)) if is_link(&p) => return Err(CoreError::NotAllowed),
            Some((p, _)) => p,
            None => return Err(CoreError::ItemChanged),
        };
        let text = fs::read_to_string(&source).map_err(|e| CoreError::Io(e.to_string()))?;
        let mut text = set_key(&text, "Hidden", if enabled { "false" } else { "true" }, false);
        if enabled {
            text = set_key(&text, "X-GNOME-Autostart-enabled", "true", true);
        }
        fs::create_dir_all(&self.user).map_err(|e| CoreError::Io(e.to_string()))?;
        replace(&target, &self.user.join(format!(".{name}.zeyra-tmp")), &text)
            .map_err(|e| CoreError::Io(e.to_string()))
    }
}

/// Önce yanındaki geçici dosyaya yazar ve diske indirir, sonra yerine koyar: yarıda kalan yazım
/// kullanıcının dosyasını boş veya eksik bırakmaz. Varsa eski dosyanın izinleri korunur.
fn replace(target: &Path, tmp: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    // Kullanıcı dosyayı salt okunur yaptıysa yerine koyarak da değiştirilmez.
    if fs::metadata(target).is_ok_and(|m| m.permissions().readonly()) {
        return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
    }
    // Önceki yarım yazımdan kalan geçici dosya.
    if fs::symlink_metadata(tmp).is_ok_and(|m| m.is_file()) {
        fs::remove_file(tmp)?;
    }
    let result = (|| {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        if let Ok(meta) = fs::metadata(target) {
            fs::set_permissions(tmp, meta.permissions())?;
        }
        fs::rename(tmp, target)
    })();
    if result.is_err() && fs::symlink_metadata(tmp).is_ok_and(|m| m.is_file()) {
        let _ = fs::remove_file(tmp);
    }
    result
}
