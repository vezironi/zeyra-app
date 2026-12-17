//! Kaldırma: kabuksuz başlatma, MSI'da her zaman `/x`, bitişi kayıttan anlama.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use zeyra_core::app::App;
use zeyra_core::apps::linux::Runner;
use zeyra_core::apps::uninstall::{split_command, Args, Launcher};
use zeyra_core::apps::{AppEntry, AppKind, AppRecord, AppSource, Uninstall};
use zeyra_core::safety::SafetyPolicy;
use zeyra_core::trash::FakeTrash;
use zeyra_core::CoreError;

fn app(dir: &Path) -> App {
    App::open(&dir.join("veri"), Box::new(FakeTrash::new(dir)), Box::new(SafetyPolicy::for_current_user))
        .unwrap()
}

struct Fixed(Vec<AppRecord>);
impl AppSource for Fixed {
    fn list(&self) -> Vec<AppRecord> {
        self.0.clone()
    }
}

#[derive(Clone, Default)]
struct Spy(Arc<Mutex<Vec<(PathBuf, Args)>>>);
impl Launcher for Spy {
    fn run(&self, program: &Path, args: Args) -> Result<(), CoreError> {
        self.0.lock().unwrap().push((program.to_owned(), args));
        Ok(())
    }
}

fn record(id: &str, kind: AppKind, uninstall: Uninstall) -> AppRecord {
    AppRecord {
        entry: AppEntry {
            id: id.into(),
            name: "Deneme".into(),
            publisher: "Zeyra".into(),
            bytes: None,
            installed: None,
            kind,
        },
        uninstall,
        install_location: None,
        family: None,
    }
}

#[test]
fn split_command_cases() {
    assert_eq!(split_command(r#""C:\A B\u.exe" /S"#), Some((PathBuf::from(r"C:\A B\u.exe"), "/S".into())));
    assert_eq!(
        split_command(r"C:\Program Files\X\unins000.exe /SILENT"),
        Some((PathBuf::from(r"C:\Program Files\X\unins000.exe"), "/SILENT".into()))
    );
    assert_eq!(split_command(r"C:\X\U.EXE"), Some((PathBuf::from(r"C:\X\U.EXE"), String::new())));
    assert_eq!(split_command("rundll32.exe x"), None);
    assert_eq!(split_command(""), None);
}

#[test]
fn msi_always_removes() {
    let tmp = tempfile::tempdir().unwrap();
    let spy = Spy::default();
    let g = "{12345678-1234-1234-1234-123456789ABC}";
    let a = app(tmp.path())
        .with_apps(vec![Box::new(Fixed(vec![
            record("hkcu:a", AppKind::Desktop, Uninstall::Msi(g.into())),
            record("hkcu:b", AppKind::Desktop, Uninstall::Command(format!("MsiExec.exe /I{g}"))),
        ]))])
        .with_launcher(Box::new(spy.clone()));
    a.apps();
    a.uninstall("hkcu:a").unwrap();
    a.uninstall("hkcu:b").unwrap();
    for (program, args) in spy.0.lock().unwrap().iter() {
        assert!(program.is_absolute() && program.ends_with("msiexec.exe"), "{program:?}");
        assert_eq!(*args, Args::Raw(format!("/x {g}")));
    }
}

#[test]
fn unknown_or_stale_id_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let a = app(tmp.path()).with_apps(vec![]).with_launcher(Box::new(Spy::default()));
    assert_eq!(a.uninstall("hkcu:yok"), Err(CoreError::ItemChanged));
}

struct Plan;
impl Runner for Plan {
    fn run(&self, program: &str, _: &[&str]) -> Option<String> {
        Some(match program.rsplit('/').next().unwrap() {
            "apt-get" => "Remv a [1]\nRemv b [2]\n".into(),
            "dpkg-query" => "a no optional\nb yes required\n".into(),
            _ => String::new(),
        })
    }
}

#[test]
fn blocked_plan_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let spy = Spy::default();
    let a = app(tmp.path())
        .with_apps(vec![Box::new(Fixed(vec![record(
            "apt:a",
            AppKind::Apt,
            Uninstall::Package(vec!["a".into()]),
        )]))])
        .with_launcher(Box::new(spy.clone()))
        .with_runner(Box::new(Plan));
    a.apps();
    assert_eq!(a.removal_plan("apt:a").unwrap().blocked_by.as_deref(), Some("b"));
    assert_eq!(a.uninstall("apt:a"), Err(CoreError::Blocked("b".into())));
    assert!(spy.0.lock().unwrap().is_empty(), "hiçbir komut çalışmaz");
}

#[cfg(windows)]
mod real {
    use super::*;
    use windows_registry::CURRENT_USER;
    use zeyra_core::apps::uninstall::SystemLauncher;
    use zeyra_core::apps::windows::{RegRoot, RegistryApps};

    struct Key(String);
    impl Drop for Key {
        fn drop(&mut self) {
            let _ = CURRENT_USER.remove_tree(&self.0);
        }
    }

    /// Sahte uygulama: kaldırıcısı `reg.exe`; `delete` ile kaydını siler, `query` ile hiçbir şey yapmaz.
    fn fake(verb: &str) -> (Key, tempfile::TempDir, App) {
        let base = format!(r"Software\ZeyraTest-{}", uuid::Uuid::new_v4());
        let key = format!(r"{base}\Uninstall\Deneme");
        let k = CURRENT_USER.create(&key).unwrap();
        k.set_string("DisplayName", "Zeyra Deneme").unwrap();
        let reg = std::env::var("SystemRoot").unwrap() + r"\System32\reg.exe";
        let extra = if verb == "delete" { " /f" } else { "" };
        k.set_string("UninstallString", format!(r#""{reg}" {verb} "HKCU\{key}"{extra}"#)).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let a = app(tmp.path())
            .with_apps(vec![Box::new(RegistryApps {
                roots: vec![(RegRoot::CurrentUser, format!(r"{base}\Uninstall"))],
            })])
            .with_launcher(Box::new(SystemLauncher));
        (Key(base), tmp, a)
    }

    #[test]
    fn windows_fake_app_roundtrip() {
        let (_k, tmp, a) = fake("delete");
        assert_eq!(a.apps().len(), 1);
        a.uninstall("hkcu:Deneme").unwrap();
        assert!(!a.still_installed("hkcu:Deneme"));
        let saved = std::fs::read_to_string(tmp.path().join("veri/removed-apps.json")).unwrap();
        assert!(saved.contains("Zeyra Deneme"), "{saved}");
    }

    #[test]
    fn cancelled_uninstaller_keeps_app() {
        let (_k, tmp, a) = fake("query");
        a.apps();
        a.uninstall("hkcu:Deneme").unwrap();
        assert!(a.still_installed("hkcu:Deneme"));
        assert!(!tmp.path().join("veri/removed-apps.json").exists());
    }
}
