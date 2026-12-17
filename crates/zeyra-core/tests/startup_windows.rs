//! Windows başlangıç öğeleri. Yalnızca `HKCU\Software\ZeyraTest-<uuid>` altına yazar ve onu siler;
//! kullanıcının gerçek başlangıç kayıtlarına dokunmaz.
#![cfg(windows)]
use std::fs;
use windows_registry::{Type, CURRENT_USER};
use zeyra_core::startup::windows::WinStartup;
use zeyra_core::startup::{StartupBackend, StartupItem, StartupSource};
use zeyra_core::CoreError;

struct TestKey {
    base: String,
    _folder: tempfile::TempDir,
    b: WinStartup,
}

impl Drop for TestKey {
    fn drop(&mut self) {
        let _ = CURRENT_USER.remove_tree(&self.base);
    }
}

fn setup() -> TestKey {
    let base = format!(r"Software\ZeyraTest-{}", uuid::Uuid::new_v4());
    let folder = tempfile::tempdir().unwrap();
    let b = WinStartup {
        user_base: base.clone(),
        machine: false,
        user_folder: folder.path().to_owned(),
        common_folder: None,
    };
    CURRENT_USER.create(format!(r"{base}\Run")).unwrap();
    TestKey { base, _folder: folder, b }
}

impl TestKey {
    fn run(&self, name: &str, cmd: &str) {
        CURRENT_USER.create(format!(r"{}\Run", self.base)).unwrap().set_string(name, cmd).unwrap();
    }
    fn mark(&self, sub: &str, name: &str, bytes: &[u8]) {
        let k = CURRENT_USER.create(format!(r"{}\Explorer\StartupApproved\{sub}", self.base)).unwrap();
        k.set_bytes(name, Type::Bytes, bytes).unwrap();
    }
    fn read_mark(&self, sub: &str, name: &str) -> Vec<u8> {
        let k = CURRENT_USER.open(format!(r"{}\Explorer\StartupApproved\{sub}", self.base)).unwrap();
        k.get_bytes(name).unwrap()
    }
    fn item(&self, id: &str) -> StartupItem {
        self.b.list().into_iter().find(|i| i.id == id).unwrap()
    }
}

#[test]
fn run_values_are_listed_enabled() {
    let t = setup();
    t.run("A", r"C:\a.exe -x");
    let a = t.item("hkcu-run:A");
    assert_eq!(a.command, r"C:\a.exe -x");
    assert_eq!(a.source, StartupSource::UserRegistry);
    assert!(a.enabled && a.can_toggle);
}

#[test]
fn approved_byte_decides() {
    let t = setup();
    for (name, first, on) in [("A", 3u8, false), ("B", 6, true), ("C", 7, false), ("D", 2, true)] {
        t.run(name, "x.exe");
        let mut v = vec![0u8; 12];
        v[0] = first;
        t.mark("Run", name, &v);
        assert_eq!(t.item(&format!("hkcu-run:{name}")).enabled, on, "{name}");
    }
}

#[test]
fn toggle_writes_only_the_mark() {
    let t = setup();
    t.run("A", r"C:\a.exe -x");
    let run = || CURRENT_USER.open(format!(r"{}\Run", t.base)).unwrap().get_string("A").unwrap();
    t.b.set(&t.item("hkcu-run:A"), false).unwrap();
    let off = t.read_mark("Run", "A");
    assert_eq!((off.len(), off[0]), (12, 3));
    assert!(!t.item("hkcu-run:A").enabled);
    assert_eq!(run(), r"C:\a.exe -x");
    t.b.set(&t.item("hkcu-run:A"), true).unwrap();
    assert_eq!(t.read_mark("Run", "A"), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(run(), r"C:\a.exe -x");
    assert!(t.item("hkcu-run:A").enabled);
}

#[test]
fn folder_item_toggles() {
    let t = setup();
    let lnk = t.b.user_folder.join("B.lnk");
    fs::write(&lnk, "kısayol").unwrap();
    fs::write(t.b.user_folder.join("desktop.ini"), "x").unwrap();
    let items = t.b.list();
    assert_eq!(items.len(), 1, "desktop.ini listelenmez");
    let b = t.item("hkcu-folder:B.lnk");
    assert_eq!((b.name.as_str(), b.source), ("B", StartupSource::UserFolder));
    t.b.set(&b, false).unwrap();
    assert_eq!(t.read_mark("StartupFolder", "B.lnk")[0], 3);
    assert_eq!(fs::read_to_string(&lnk).unwrap(), "kısayol");
}

#[test]
fn machine_items_are_read_only() {
    let mut t = setup();
    t.b.machine = true;
    assert!(t
        .b
        .list()
        .iter()
        .filter(|i| i.id.starts_with("hklm") || i.id.starts_with("common"))
        .all(|i| !i.can_toggle));
    let fake = StartupItem {
        id: "hklm-run:X".into(),
        name: "X".into(),
        command: "x".into(),
        source: StartupSource::MachineRegistry,
        enabled: true,
        can_toggle: false,
        icon: None,
    };
    assert_eq!(t.b.set(&fake, false), Err(CoreError::NotAllowed));
}

#[test]
fn folders_links_and_unnamed_value_are_not_items() {
    let t = setup();
    t.run("", r"C:\varsayilan.exe");
    t.run("A", r"C:\a.exe");
    let target = tempfile::tempdir().unwrap();
    let out = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(t.b.user_folder.join("Bağlantı"))
        .arg(target.path())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    fs::create_dir(t.b.user_folder.join("Klasör")).unwrap();
    let ids: Vec<String> = t.b.list().into_iter().map(|i| i.id).collect();
    assert_eq!(ids, ["hkcu-run:A"]);
}

#[test]
fn unreadable_name_is_listed_but_not_toggleable() {
    use std::os::windows::ffi::OsStringExt;
    let t = setup();
    let mut wide: Vec<u16> = vec![0xD800];
    wide.extend("bozuk.lnk".encode_utf16());
    fs::write(t.b.user_folder.join(std::ffi::OsString::from_wide(&wide)), "x").unwrap();
    let items = t.b.list();
    assert_eq!(items.len(), 1, "listeden düşmez");
    assert!(!items[0].can_toggle, "işaret yanlış ada yazılırdı");
}
