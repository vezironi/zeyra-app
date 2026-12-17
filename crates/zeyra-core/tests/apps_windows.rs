//! Windows kaldırma kayıtları. Yalnızca `HKCU\Software\ZeyraTest-<uuid>` altına yazar ve onu siler.
#![cfg(windows)]
use windows_registry::CURRENT_USER;
use zeyra_core::apps::windows::{RegRoot, RegistryApps};
use zeyra_core::apps::{AppKind, AppRecord, AppSource, Uninstall};

struct Key(String);
impl Drop for Key {
    fn drop(&mut self) {
        let _ = CURRENT_USER.remove_tree(&self.0);
    }
}

fn setup() -> (Key, RegistryApps) {
    let base = format!(r"Software\ZeyraTest-{}", uuid::Uuid::new_v4());
    let apps = RegistryApps { roots: vec![(RegRoot::CurrentUser, format!(r"{base}\Uninstall"))] };
    (Key(base), apps)
}

fn add(k: &Key, name: &str, strings: &[(&str, &str)], dwords: &[(&str, u32)]) {
    let key = CURRENT_USER.create(format!(r"{}\Uninstall\{name}", k.0)).unwrap();
    for (n, v) in strings {
        key.set_string(n, v).unwrap();
    }
    for (n, v) in dwords {
        key.set_u32(n, *v).unwrap();
    }
}

fn find<'a>(list: &'a [AppRecord], id: &str) -> Option<&'a AppRecord> {
    list.iter().find(|r| r.entry.id == id)
}

#[test]
fn lists_visible_entries() {
    let (k, apps) = setup();
    add(
        &k,
        "Deneme",
        &[
            ("DisplayName", "Deneme Uygulaması"),
            ("Publisher", "Zeyra"),
            ("UninstallString", r#""C:\D\unins.exe" /S"#),
            ("InstallDate", "20251203"),
            ("InstallLocation", r"C:\D\"),
        ],
        &[("EstimatedSize", 2048)],
    );
    let list = apps.list().unwrap();
    let r = find(&list, "hkcu:Deneme").expect("listelenir");
    assert_eq!(r.entry.name, "Deneme Uygulaması");
    assert_eq!(r.entry.publisher, "Zeyra");
    assert_eq!(r.entry.bytes, Some(2048 * 1024));
    assert_eq!(r.entry.installed.as_deref(), Some("2025-12-03"));
    assert_eq!(r.entry.kind, AppKind::Desktop);
    assert!(matches!(&r.uninstall, Uninstall::Command(c) if c == r#""C:\D\unins.exe" /S"#));
    assert_eq!(r.install_location.as_deref(), Some(std::path::Path::new(r"C:\D")));
}

#[test]
fn hides_components_updates_and_broken() {
    let (k, apps) = setup();
    let u = ("UninstallString", "C:\\x.exe");
    add(&k, "Bilesen", &[("DisplayName", "Bileşen"), u], &[("SystemComponent", 1)]);
    add(&k, "Guncelleme", &[("DisplayName", "Güncelleme"), u, ("ParentKeyName", "Ana")], &[]);
    add(&k, "Duzeltme", &[("DisplayName", "Düzeltme"), u, ("ReleaseType", "Hotfix")], &[]);
    add(&k, "Adsiz", &[u], &[]);
    add(&k, "Kaldiricisiz", &[("DisplayName", "Kaldırıcısız")], &[]);
    assert!(apps.list().unwrap().is_empty());
}

#[test]
fn msi_entry_uses_product_code() {
    let (k, apps) = setup();
    let code = "{12345678-1234-1234-1234-123456789ABC}";
    add(
        &k,
        code,
        &[("DisplayName", "Msi"), ("UninstallString", &format!("MsiExec.exe /I{code}"))],
        &[("WindowsInstaller", 1)],
    );
    let list = apps.list().unwrap();
    let r = find(&list, &format!("hkcu:{code}")).unwrap();
    assert!(matches!(&r.uninstall, Uninstall::Msi(c) if c == code));
}

#[test]
fn bad_date_is_none() {
    let (k, apps) = setup();
    add(&k, "T", &[("DisplayName", "T"), ("UninstallString", "C:\\t.exe"), ("InstallDate", "2025-13")], &[]);
    assert_eq!(find(&apps.list().unwrap(), "hkcu:T").unwrap().entry.installed, None);
}

/// Kayıtta simge yoksa kaldırıcı programının simgesi kullanılır (çoğu zaman uygulamanın simgesidir).
#[test]
fn icon_falls_back_to_the_uninstaller() {
    use zeyra_core::icons::IconSource;
    let (k, apps) = setup();
    let un = std::env::var("SystemRoot").unwrap() + r"\explorer.exe";
    let cmd = format!(r#""{un}" --uninstall"#);
    add(&k, "Ikonsuz", &[("DisplayName", "İkonsuz"), ("UninstallString", &cmd)], &[]);
    let list = apps.list().unwrap();
    assert_eq!(
        find(&list, "hkcu:Ikonsuz").unwrap().icon,
        Some(IconSource::File { path: un.into(), index: 0 })
    );
}

/// Güncellemeden sonra kalkmış simge yolu yerine kaldırıcının simgesi kullanılır.
#[test]
fn stale_display_icon_falls_back() {
    use zeyra_core::icons::IconSource;
    let (k, apps) = setup();
    let exe = std::env::var("SystemRoot").unwrap() + r"\explorer.exe";
    add(
        &k,
        "Eski",
        &[
            ("DisplayName", "Eski"),
            ("DisplayIcon", r"C:\yok\app-1.0\app.ico"),
            ("UninstallString", &format!(r#""{exe}" --uninstall"#)),
        ],
        &[],
    );
    let list = apps.list().unwrap();
    assert_eq!(find(&list, "hkcu:Eski").unwrap().icon, Some(IconSource::File { path: exe.into(), index: 0 }));
}

/// Kayıtta simge yoksa kurulum klasöründeki uygulama programı, kaldırıcıdan önce gelir.
#[test]
fn install_folder_program_before_uninstaller() {
    use zeyra_core::icons::IconSource;
    let (k, apps) = setup();
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("Uyg.exe");
    std::fs::write(&exe, "").unwrap();
    let un = std::env::var("SystemRoot").unwrap() + r"\explorer.exe";
    let loc = dir.path().display().to_string();
    add(
        &k,
        "Uyg",
        &[("DisplayName", "Uyg"), ("InstallLocation", &loc), ("UninstallString", &format!(r#""{un}""#))],
        &[],
    );
    assert_eq!(
        find(&apps.list().unwrap(), "hkcu:Uyg").unwrap().icon,
        Some(IconSource::File { path: exe, index: 0 })
    );
}
