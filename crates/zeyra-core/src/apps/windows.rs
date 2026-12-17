//! Windows kaldırma kayıtları (`...\CurrentVersion\Uninstall`).
use super::{AppEntry, AppKind, AppRecord, AppSource, Uninstall};
use std::path::PathBuf;
use windows_registry::{Key, CURRENT_USER, LOCAL_MACHINE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegRoot {
    CurrentUser,
    LocalMachine,
}

pub struct RegistryApps {
    /// Kök ve `Uninstall` anahtarının yolu.
    pub roots: Vec<(RegRoot, String)>,
}

impl RegistryApps {
    pub fn current() -> Self {
        Self {
            roots: vec![
                (RegRoot::LocalMachine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall".into()),
                (
                    RegRoot::LocalMachine,
                    r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall".into(),
                ),
                (RegRoot::CurrentUser, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall".into()),
            ],
        }
    }
}

fn root_key(r: RegRoot) -> &'static Key {
    match r {
        RegRoot::CurrentUser => CURRENT_USER,
        RegRoot::LocalMachine => LOCAL_MACHINE,
    }
}

fn prefix(r: RegRoot, path: &str) -> &'static str {
    match r {
        RegRoot::CurrentUser => "hkcu",
        RegRoot::LocalMachine if path.to_ascii_lowercase().contains("wow6432node") => "hklm32",
        RegRoot::LocalMachine => "hklm",
    }
}

/// `yyyymmdd` → `YYYY-MM-DD`; geçersizse `None`.
fn date(s: &str) -> Option<String> {
    let s = s.trim();
    let ok = s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit());
    let (m, d): (u32, u32) = (s.get(4..6)?.parse().ok()?, s.get(6..8)?.parse().ok()?);
    (ok && (1..=12).contains(&m) && (1..=31).contains(&d))
        .then(|| format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..]))
}

fn is_guid(s: &str) -> bool {
    s.len() == 38
        && s.starts_with('{')
        && s.ends_with('}')
        && s[1..37].chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn record(key: &Key, name: &str, prefix: &str) -> Option<AppRecord> {
    let text = |n: &str| key.get_string(n).ok().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let number = |n: &str| key.get_u32(n).ok();
    if number("SystemComponent") == Some(1) || text("ParentKeyName").is_some() {
        return None;
    }
    if text("ReleaseType").is_some_and(|t| matches!(t.as_str(), "Update" | "Hotfix" | "Security Update")) {
        return None;
    }
    let display = text("DisplayName")?;
    let command = text("UninstallString")?;
    let uninstall = if number("WindowsInstaller") == Some(1) && is_guid(name) {
        Uninstall::Msi(name.to_owned())
    } else {
        Uninstall::Command(command)
    };
    let location = text("InstallLocation")
        .map(|l| l.trim_matches('"').trim_end_matches('\\').to_owned())
        .filter(|l| !l.is_empty())
        .map(PathBuf::from);
    // Güncellemeden sonra kalkmış simge yolu kullanılmaz.
    let exists = |s: &crate::icons::IconSource| match s {
        // Ağ yoluna hiç dokunulmaz: erişilemezse liste donar.
        crate::icons::IconSource::File { path, .. } | crate::icons::IconSource::Image(path) => {
            !path.to_string_lossy().starts_with("\\\\") && path.is_file()
        }
    };
    // Sıra: kayıttaki simge, kurulum klasöründeki app.ico ve uygulamanın adını taşıyan program, kaldırıcı.
    let in_folder = |file: String| {
        location.as_ref().map(|l| crate::icons::IconSource::File { path: l.join(file), index: 0 })
    };
    let uninstaller = match &uninstall {
        Uninstall::Command(c) => super::uninstall::split_command(c)
            .map(|(path, _)| crate::icons::IconSource::File { path, index: 0 }),
        _ => None,
    };
    let icon = [
        text("DisplayIcon").and_then(|d| crate::icons::parse_display_icon(&d)),
        in_folder("app.ico".into()),
        in_folder(format!("{display}.exe")),
        uninstaller,
    ]
    .into_iter()
    .flatten()
    .find(exists);
    Some(AppRecord {
        entry: AppEntry {
            id: format!("{prefix}:{name}"),
            name: display,
            publisher: text("Publisher").unwrap_or_default(),
            bytes: number("EstimatedSize").filter(|&k| k > 0).map(|k| u64::from(k) * 1024),
            installed: text("InstallDate").and_then(|d| date(&d)),
            kind: AppKind::Desktop,
        },
        uninstall,
        install_location: location,
        family: None,
        icon,
    })
}

impl AppSource for RegistryApps {
    /// Bulunmayan anahtar boş sayılır; kayıt defteri okunabilir.
    fn list(&self) -> Option<Vec<AppRecord>> {
        let mut out = Vec::new();
        for (root, path) in &self.roots {
            let Ok(list) = root_key(*root).open(path) else { continue };
            let Ok(names) = list.keys() else { continue };
            for name in names {
                if let Some(r) = list.open(&name).ok().and_then(|k| record(&k, &name, prefix(*root, path))) {
                    out.push(r);
                }
            }
        }
        Some(out)
    }
}
