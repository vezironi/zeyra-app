//! Başlangıç öğeleri, uygulama katmanı: kimlikle değiştirme ve değişmiş öğeyi reddetme.
use std::fs;
use std::path::PathBuf;
use zeyra_core::app::App;
use zeyra_core::safety::SafetyPolicy;
use zeyra_core::startup::autostart::Autostart;
use zeyra_core::startup::{StartupBackend, StartupItem, StartupSource};
use zeyra_core::trash::FakeTrash;
use zeyra_core::CoreError;

fn setup() -> (tempfile::TempDir, App, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let user = tmp.path().join("autostart");
    fs::create_dir_all(&user).unwrap();
    fs::write(user.join("a.desktop"), "[Desktop Entry]\nName=A\nExec=a\n").unwrap();
    let backend = Autostart { user: user.clone(), system: vec![] };
    let a = App::open(
        &tmp.path().join("veri"),
        Box::new(FakeTrash::new(tmp.path())),
        Box::new(SafetyPolicy::for_current_user),
    )
    .unwrap()
    .with_startup(Box::new(backend));
    (tmp, a, user)
}

const ID: &str = "autostart:a.desktop";

#[test]
fn toggles_by_id() {
    let (_t, a, _u) = setup();
    assert!(a.startup_items()[0].enabled);
    let off = a.set_startup(ID, false).unwrap();
    assert!(!off.enabled);
    assert!(!a.startup_items()[0].enabled);
    assert!(a.set_startup(ID, true).unwrap().enabled);
}

#[test]
fn unknown_id_is_rejected() {
    let (_t, a, _u) = setup();
    assert_eq!(a.set_startup(ID, false), Err(CoreError::ItemChanged), "liste alınmadan");
    a.startup_items();
    assert_eq!(a.set_startup("autostart:yok.desktop", false), Err(CoreError::ItemChanged));
}

#[test]
fn changed_after_listing_is_rejected() {
    let (_t, a, u) = setup();
    a.startup_items();
    let changed = "[Desktop Entry]\nName=A\nExec=a --yeni\n";
    fs::write(u.join("a.desktop"), changed).unwrap();
    assert_eq!(a.set_startup(ID, false), Err(CoreError::ItemChanged));
    assert_eq!(fs::read_to_string(u.join("a.desktop")).unwrap(), changed);
}

/// Yalnızca gösterilen (yönetici gerektiren) tek öğe; yazılırsa test başarısız olur.
struct ReadOnly;
impl StartupBackend for ReadOnly {
    fn list(&self) -> Vec<StartupItem> {
        vec![StartupItem {
            id: "hklm-run:X".into(),
            name: "X".into(),
            command: "x".into(),
            source: StartupSource::MachineRegistry,
            enabled: true,
            can_toggle: false,
            icon: None,
        }]
    }
    fn set(&self, _: &StartupItem, _: bool) -> Result<(), CoreError> {
        panic!("salt okunur öğeye yazıldı")
    }
}

#[test]
fn read_only_item_is_rejected() {
    let (_t, a, _u) = setup();
    let a = a.with_startup(Box::new(ReadOnly));
    a.startup_items();
    assert_eq!(a.set_startup("hklm-run:X", false), Err(CoreError::NotAllowed));
}
