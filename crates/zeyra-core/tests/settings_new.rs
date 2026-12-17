//! Yeni ayarlar: varsayılanlar, eşikler ve Zeyra'nın bilgisayarla başlaması.
mod common;
use common::*;
use std::fs;
use std::path::Path;
use zeyra_core::app::{App, DiskView};
use zeyra_core::settings::Settings;
use zeyra_core::startup::self_entry::SelfStartup;
use zeyra_core::trash::FakeTrash;

#[test]
fn old_settings_file_gets_defaults() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("settings.json");
    fs::write(
        &p,
        r#"{"language":"tr","theme":"dark","scanFolders":[],"excluded":["C:\\gizli"],"onboarded":true}"#,
    )
    .unwrap();
    let l = Settings::load(&p);
    assert!(!l.was_corrupt);
    let s = l.settings;
    assert_eq!(
        (s.large_threshold_mb, s.scan_on_start, s.low_space_percent, s.definitions_max_days),
        (100, true, 10, 7)
    );
    assert_eq!(s.excluded.len(), 1, "eski ayarlar korunur");
    assert!(s.auto_update, "otomatik güncelleme varsayılan açık");
    assert_eq!(Settings::default().large_threshold_mb, 100);
}

#[test]
fn large_threshold_changes_care_count() {
    let w = world();
    let base = w.policy();
    let policy = move |excluded| zeyra_core::safety::SafetyPolicy { excluded, ..base.clone() };
    let disk = w.root.join("disk");
    fs::create_dir_all(disk.join("V")).unwrap();
    fs::write(disk.join("V/film.mkv"), vec![1u8; 150 << 20]).unwrap();
    let a = App::open(&w.root.join("veri"), Box::new(FakeTrash::new(&w.root)), Box::new(policy)).unwrap();
    let d = DiskView {
        mount: disk.display().to_string(),
        label: String::new(),
        total_bytes: 1 << 40,
        free_bytes: 1 << 39,
    };
    a.build_index(std::slice::from_ref(&d), false, &|_| {});
    assert_eq!(a.care_summary().large.map(|l| l.count), Some(1));
    let mut s = a.startup().settings;
    s.large_threshold_mb = 500;
    a.save_settings(s).unwrap();
    assert_eq!(a.care_summary().large.map(|l| l.count), Some(0));
}

#[test]
fn linux_style_self_startup_file() {
    let t = tempfile::tempdir().unwrap();
    let s = SelfStartup { run_key: None, autostart: t.path().join("autostart") };
    let exe = Path::new("/opt/zeyra/zeyra");
    assert!(!s.enabled(exe));
    s.set(true, exe).unwrap();
    let text = fs::read_to_string(t.path().join("autostart/zeyra.desktop")).unwrap();
    assert!(text.contains("Exec=\"/opt/zeyra/zeyra\"") && text.contains("[Desktop Entry]"), "{text}");
    assert!(s.enabled(exe));
    fs::write(t.path().join("autostart/baska.desktop"), "x").unwrap();
    s.set(false, exe).unwrap();
    assert!(!s.enabled(exe));
    assert!(t.path().join("autostart/baska.desktop").exists(), "başka dosyaya dokunulmaz");
}

#[cfg(windows)]
#[test]
fn windows_self_startup_roundtrip() {
    use windows_registry::CURRENT_USER;
    let base = format!(r"Software\ZeyraTest-{}\Run", uuid::Uuid::new_v4());
    // Bir assert başarısız olsa da test anahtarı silinir.
    let _guard = Cleanup(base.trim_end_matches(r"\Run").to_owned());
    CURRENT_USER.create(&base).unwrap().set_string("Komsu", "x.exe").unwrap();
    let s = SelfStartup { run_key: Some(base.clone()), autostart: Default::default() };
    let exe = Path::new(r"C:\Program Files\Zeyra\zeyra.exe");
    s.set(true, exe).unwrap();
    assert!(s.enabled(exe));
    assert!(!s.enabled(Path::new(r"C:\eski\zeyra.exe")), "başka exe'yi gösteren kayıt açık sayılmaz");
    assert!(s.enabled(Path::new(r"c:\program files\zeyra\ZEYRA.EXE")), "harf büyüklüğü fark etmez");
    let key = CURRENT_USER.open(&base).unwrap();
    assert_eq!(key.get_string("Zeyra").unwrap(), r#""C:\Program Files\Zeyra\zeyra.exe""#);
    s.set(false, exe).unwrap();
    assert!(!s.enabled(exe));
    assert!(key.get_string("Zeyra").is_err());
    assert_eq!(key.get_string("Komsu").unwrap(), "x.exe", "komşu değer kalır");
}

#[cfg(windows)]
struct Cleanup(String);
#[cfg(windows)]
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = windows_registry::CURRENT_USER.remove_tree(&self.0);
    }
}

#[test]
fn linux_self_startup_hidden_counts_as_off() {
    let t = tempfile::tempdir().unwrap();
    let s = SelfStartup { run_key: None, autostart: t.path().join("autostart") };
    let exe = Path::new("/opt/zeyra/zeyra");
    s.set(true, exe).unwrap();
    let f = t.path().join("autostart/zeyra.desktop");
    let text = fs::read_to_string(&f).unwrap();
    fs::write(&f, format!("{text}Hidden=true\n")).unwrap();
    assert!(!s.enabled(exe), "Başlangıç ekranında kapatılan kayıt kapalı görünür");
    s.set(true, exe).unwrap();
    assert!(s.enabled(exe));
}

#[test]
fn appimage_path_is_used_for_self_startup() {
    use zeyra_core::startup::self_entry::launch_path;
    let exe = Path::new("/tmp/.mount_abc/usr/bin/zeyra");
    assert_eq!(launch_path(exe, Some("/home/u/Zeyra.AppImage".into())), Path::new("/home/u/Zeyra.AppImage"));
    assert_eq!(launch_path(exe, None), exe);
    assert_eq!(launch_path(exe, Some("".into())), exe);
}

#[cfg(windows)]
#[test]
fn windows_self_startup_respects_startup_approved() {
    use windows_registry::{Type, CURRENT_USER};
    let root = format!(r"Software\ZeyraTest-{}", uuid::Uuid::new_v4());
    let run = format!(r"{root}\Run");
    let approved = format!(r"{root}\Explorer\StartupApproved\Run");
    let s = SelfStartup { run_key: Some(run.clone()), autostart: Default::default() };
    let exe = Path::new(r"C:\Program Files\Zeyra\zeyra.exe");
    s.set(true, exe).unwrap();
    let mut off = [0u8; 12];
    off[0] = 3;
    CURRENT_USER.create(&approved).unwrap().set_bytes("Zeyra", Type::Bytes, &off).unwrap();
    let off_seen = !s.enabled(exe);
    s.set(true, exe).unwrap();
    let on_again = s.enabled(exe);
    let _ = CURRENT_USER.remove_tree(&root);
    assert!(off_seen, "Başlangıç ekranında kapatılan kayıt kapalı görünür");
    assert!(on_again, "Ayarlardan açınca kapalı işareti kalkar");
}

#[test]
fn linux_exec_line_is_escaped_and_compared() {
    let t = tempfile::tempdir().unwrap();
    let s = SelfStartup { run_key: None, autostart: t.path().join("autostart") };
    let exe = Path::new("/opt/a b%$/zeyra");
    s.set(true, exe).unwrap();
    let text = fs::read_to_string(t.path().join("autostart/zeyra.desktop")).unwrap();
    assert!(text.contains("Exec=\"/opt/a b%%\\\\$/zeyra\"\n"), "{text}");
    assert!(s.enabled(exe));
    assert!(!s.enabled(Path::new("/eski/zeyra")), "başka programı gösteren kayıt açık sayılmaz");
}

#[test]
fn out_of_range_settings_are_clamped_not_reset() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("settings.json");
    fs::write(
        &p,
        r#"{"onboarded":true,"lowSpacePercent":300,"largeThresholdMb":200,"definitionsMaxDays":0}"#,
    )
    .unwrap();
    let l = Settings::load(&p);
    assert!(!l.was_corrupt, "liste dışı değer bütün ayarları sıfırlamaz");
    let s = l.settings;
    assert!(s.onboarded);
    assert_eq!((s.low_space_percent, s.large_threshold_mb, s.definitions_max_days), (20, 100, 3));
}

#[test]
fn linux_entry_written_by_an_older_zeyra_still_counts() {
    let t = tempfile::tempdir().unwrap();
    let dir = t.path().join("autostart");
    fs::create_dir_all(&dir).unwrap();
    // Önceki sürümün yazdığı biçim: yalnızca tırnak.
    fs::write(
        dir.join("zeyra.desktop"),
        "[Desktop Entry]\nType=Application\nName=Zeyra\nExec=\"/opt/zeyra/zeyra\"\nX-GNOME-Autostart-enabled=true\n",
    )
    .unwrap();
    let s = SelfStartup { run_key: None, autostart: dir };
    assert!(s.enabled(Path::new("/opt/zeyra/zeyra")));
}
