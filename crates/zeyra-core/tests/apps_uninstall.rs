//! Kaldırma: kabuksuz başlatma, MSI'da her zaman `/x`, bitişi kayıttan anlama.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use zeyra_core::app::App;
use zeyra_core::apps::linux::Runner;
#[cfg(windows)]
use zeyra_core::apps::uninstall::split_command;
use zeyra_core::apps::uninstall::{Args, Launcher};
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
    fn list(&self) -> Option<Vec<AppRecord>> {
        Some(self.0.clone())
    }
}

/// Testin değiştirebildiği kaynak; `None` okunamayan listeyi temsil eder.
#[derive(Clone)]
struct Shared(Arc<Mutex<Option<Vec<AppRecord>>>>);
impl AppSource for Shared {
    fn list(&self) -> Option<Vec<AppRecord>> {
        self.0.lock().unwrap().clone()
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
        icon: None,
    }
}

// Kayıt defterindeki kaldırma komutları ve MSI yalnızca Windows'ta vardır; Linux'ta reddedilir.
#[cfg(windows)]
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

#[cfg(windows)]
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

/// Linux'ta kaldırmadan önceki kuru çalıştırma: yalnızca `d` gider, engel yok.
struct Clear;
impl Runner for Clear {
    fn run(&self, program: &str, _: &[&str]) -> Option<String> {
        Some(match program.rsplit('/').next().unwrap() {
            "apt-get" => "Remv d [1]\n".into(),
            "dpkg-query" => "d\t\toptional\n".into(),
            _ => String::new(),
        })
    }
}

struct Plan;
impl Runner for Plan {
    fn run(&self, program: &str, _: &[&str]) -> Option<String> {
        Some(match program.rsplit('/').next().unwrap() {
            "apt-get" => "Remv a [1]\nRemv b [2]\n".into(),
            "dpkg-query" => "a\t\toptional\nb\tyes\trequired\n".into(),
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

#[cfg(windows)]
#[test]
fn relative_program_must_be_a_plain_system32_name() {
    let tmp = tempfile::tempdir().unwrap();
    let real = dunce::canonicalize(tmp.path()).unwrap();
    std::fs::write(real.join("x.exe"), "").unwrap();
    // Dosyaya System32'den `..` ile ve sürücü kökünden giden yollar; ikisi de var olan bir dosyayı gösterir.
    let rest = real.join("x.exe").to_string_lossy()[3..].to_owned();
    let bad = [format!(r"..\..\{rest} /S"), format!(r"\{rest}")];
    let spy = Spy::default();
    let records = bad
        .iter()
        .enumerate()
        .map(|(n, c)| record(&format!("hkcu:{n}"), AppKind::Desktop, Uninstall::Command(c.clone())))
        .collect();
    let a = app(tmp.path()).with_apps(vec![Box::new(Fixed(records))]).with_launcher(Box::new(spy.clone()));
    a.apps();
    for (n, c) in bad.iter().enumerate() {
        assert_eq!(a.uninstall(&format!("hkcu:{n}")), Err(CoreError::NotAllowed), "{c}");
    }
    assert!(spy.0.lock().unwrap().is_empty());
}

fn shared_app(dir: &Path) -> (Shared, App) {
    // Her platformun kendi kaldırma biçimi: Windows'ta kayıttaki komut, Linux'ta paket yöneticisi.
    #[cfg(windows)]
    let (kind, how) = (AppKind::Desktop, Uninstall::Command(r"C:\d\u.exe".into()));
    #[cfg(not(windows))]
    let (kind, how) = (AppKind::Apt, Uninstall::Package(vec!["d".into()]));
    let src = Shared(Arc::new(Mutex::new(Some(vec![record("hkcu:d", kind, how)]))));
    let a = app(dir)
        .with_apps(vec![Box::new(src.clone())])
        .with_launcher(Box::new(Spy::default()))
        .with_runner(Box::new(Clear));
    a.apps();
    a.uninstall("hkcu:d").unwrap();
    (src, a)
}

#[test]
fn failed_listing_counts_as_installed() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, a) = shared_app(tmp.path());
    *src.0.lock().unwrap() = None;
    assert!(a.still_installed("hkcu:d"), "okunamayan liste kaldırıldı demek değildir");
    assert!(a.removed_apps().is_empty());
}

#[test]
fn gone_while_screen_was_closed_is_remembered() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, a) = shared_app(tmp.path());
    // Kaldırıcı sürerken ekran kapandı; uygulama gittikten sonra liste yeniden alındı.
    *src.0.lock().unwrap() = Some(vec![]);
    assert!(a.apps().is_empty());
    assert_eq!(a.removed_apps().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["hkcu:d"]);
}

/// İlk kaldırıcı test bırakana kadar açık kalır; sonrakiler hemen kapanır (kilitlenmesin).
#[derive(Clone)]
struct Slow(
    Arc<Mutex<std::sync::mpsc::Receiver<()>>>,
    Arc<std::sync::Barrier>,
    Arc<std::sync::atomic::AtomicBool>,
);
impl Launcher for Slow {
    fn run(&self, _: &Path, _: Args) -> Result<(), CoreError> {
        if !self.2.swap(true, std::sync::atomic::Ordering::SeqCst) {
            self.1.wait();
            let _ = self.0.lock().unwrap().recv();
        }
        Ok(())
    }
}

#[test]
fn second_uninstall_waits_for_the_first() {
    let tmp = tempfile::tempdir().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let started = Arc::new(std::sync::Barrier::new(2));
    #[cfg(windows)]
    let (kind, how) = (AppKind::Desktop, Uninstall::Command(r"C:\d\u.exe".into()));
    #[cfg(not(windows))]
    let (kind, how) = (AppKind::Apt, Uninstall::Package(vec!["d".into()]));
    let mut second = record("hkcu:e", kind, how.clone());
    second.entry.name = "E".into();
    let a = Arc::new(
        app(tmp.path())
            .with_apps(vec![Box::new(Fixed(vec![record("hkcu:d", kind, how), second]))])
            .with_launcher(Box::new(Slow(Arc::new(Mutex::new(rx)), started.clone(), Arc::default())))
            .with_runner(Box::new(Clear)),
    );
    a.apps();
    let first = std::thread::spawn({
        let a = a.clone();
        move || a.uninstall("hkcu:d")
    });
    started.wait();
    assert_eq!(a.uninstall("hkcu:e"), Err(CoreError::Busy("Deneme".into())), "ikinci kaldırıcı açılmaz");
    tx.send(()).unwrap();
    assert_eq!(first.join().unwrap(), Ok(()));
}

#[cfg(windows)]
#[test]
fn folder_name_with_exe_does_not_fool_unquoted_command() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("araç.exe kurulum");
    std::fs::create_dir_all(&dir).unwrap();
    let u = dir.join("unins000.exe");
    std::fs::write(&u, "x").unwrap();
    let line = format!("{} /SILENT", u.display());
    assert_eq!(split_command(&line), Some((u, "/SILENT".into())));
}

#[cfg(windows)]
#[test]
fn exe_followed_by_slash_is_still_a_program() {
    assert_eq!(
        split_command(r"C:\x\unins000.exe/SILENT"),
        Some((PathBuf::from(r"C:\x\unins000.exe"), "/SILENT".into()))
    );
}
