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
    assert!(!s.enabled());
    s.set(true, exe).unwrap();
    let text = fs::read_to_string(t.path().join("autostart/zeyra.desktop")).unwrap();
    assert!(text.contains("Exec=\"/opt/zeyra/zeyra\"") && text.contains("[Desktop Entry]"), "{text}");
    assert!(s.enabled());
    fs::write(t.path().join("autostart/baska.desktop"), "x").unwrap();
    s.set(false, exe).unwrap();
    assert!(!s.enabled());
    assert!(t.path().join("autostart/baska.desktop").exists(), "başka dosyaya dokunulmaz");
}

#[cfg(windows)]
#[test]
fn windows_self_startup_roundtrip() {
    use windows_registry::CURRENT_USER;
    let base = format!(r"Software\ZeyraTest-{}\Run", uuid::Uuid::new_v4());
    CURRENT_USER.create(&base).unwrap().set_string("Komsu", "x.exe").unwrap();
    let s = SelfStartup { run_key: Some(base.clone()), autostart: Default::default() };
    let exe = Path::new(r"C:\Program Files\Zeyra\zeyra.exe");
    s.set(true, exe).unwrap();
    assert!(s.enabled());
    let key = CURRENT_USER.open(&base).unwrap();
    assert_eq!(key.get_string("Zeyra").unwrap(), r#""C:\Program Files\Zeyra\zeyra.exe""#);
    s.set(false, exe).unwrap();
    assert!(!s.enabled());
    assert!(key.get_string("Zeyra").is_err());
    assert_eq!(key.get_string("Komsu").unwrap(), "x.exe", "komşu değer kalır");
    let _ = CURRENT_USER.remove_tree(base.trim_end_matches(r"\Run"));
}
