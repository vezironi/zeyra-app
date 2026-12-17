//! Uygulama simgeleri: kaynak ayrıştırma, çizim ve yalnızca listelenen kimlikler.
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::app::App;
use zeyra_core::apps::{AppEntry, AppKind, AppRecord, AppSource, Uninstall};
use zeyra_core::icons::{find_named, parse_display_icon, render, store_logo, IconKind, IconSource};
use zeyra_core::safety::SafetyPolicy;
use zeyra_core::trash::FakeTrash;

fn file(p: &str, index: i32) -> IconSource {
    IconSource::File { path: PathBuf::from(p), index }
}

#[test]
fn display_icon_forms() {
    assert_eq!(parse_display_icon(r#""C:\a b\x.exe",0"#), Some(file(r"C:\a b\x.exe", 0)));
    assert_eq!(parse_display_icon(r"C:\x.ico"), Some(file(r"C:\x.ico", 0)));
    assert_eq!(parse_display_icon(r"C:\y.dll,-101"), Some(file(r"C:\y.dll", -101)));
    assert_eq!(parse_display_icon(r#""C:\z.exe""#), Some(file(r"C:\z.exe", 0)));
    assert_eq!(parse_display_icon("  "), None);
    assert_eq!(parse_display_icon("goreli.exe,0"), None, "göreli yol kabul edilmez");
}

#[cfg(windows)]
#[test]
fn environment_variables_expand() {
    let root = std::env::var("SystemRoot").unwrap();
    assert_eq!(
        parse_display_icon(r"%SystemRoot%\notepad.exe,0"),
        Some(file(&format!(r"{root}\notepad.exe"), 0))
    );
}

#[cfg(windows)]
#[test]
fn renders_system_exe() {
    use base64::Engine;
    let exe = std::env::var("SystemRoot").unwrap() + r"\explorer.exe";
    let url = render(&IconSource::File { path: exe.into(), index: 0 }).expect("simge çizilir");
    let b64 = url.strip_prefix("data:image/png;base64,").expect("PNG veri adresi");
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
    let info = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    assert_eq!((info.info().width, info.info().height), (32, 32));
}

#[test]
fn missing_file_is_none() {
    assert_eq!(render(&file(r"C:\yok\x.exe", 0)), None);
    assert_eq!(render(&IconSource::Image(PathBuf::from("/yok/x.png"))), None);
}

#[test]
fn store_logo_variants() {
    let t = tempfile::tempdir().unwrap();
    fs::create_dir_all(t.path().join("Assets")).unwrap();
    let real = t.path().join("Assets/Logo.scale-200.png");
    fs::write(&real, "png").unwrap();
    assert_eq!(store_logo(&t.path().join("Assets/Logo.png")), Some(real));
    assert_eq!(store_logo(&t.path().join("Assets/Yok.png")), None);
}

#[test]
fn named_icon_lookup() {
    let t = tempfile::tempdir().unwrap();
    let put = |rel: &str| {
        let p = t.path().join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "<svg/>").unwrap();
        p
    };
    let x = put("hicolor/48x48/apps/x.png");
    let y = put("hicolor/scalable/apps/y.svg");
    let roots = vec![t.path().to_owned()];
    assert_eq!(find_named("x", &roots), Some(x));
    assert_eq!(find_named("y", &roots), Some(y.clone()));
    assert_eq!(find_named("../x", &roots), None, "ad yol parçası içeremez");
    assert!(render(&IconSource::Image(y)).unwrap().starts_with("data:image/svg+xml;base64,"));
}

struct Fixed(Vec<AppRecord>);
impl AppSource for Fixed {
    fn list(&self) -> Option<Vec<AppRecord>> {
        Some(self.0.clone())
    }
}

#[test]
fn icons_only_for_listed_ids() {
    let t = tempfile::tempdir().unwrap();
    let png = t.path().join("a.png");
    fs::write(&png, "png").unwrap();
    let rec = AppRecord {
        entry: AppEntry {
            id: "hkcu:a".into(),
            name: "A".into(),
            publisher: String::new(),
            bytes: None,
            installed: None,
            kind: AppKind::Desktop,
        },
        uninstall: Uninstall::Command(r"C:\a.exe".into()),
        install_location: None,
        family: None,
        icon: Some(IconSource::Image(png.clone())),
    };
    let a = App::open(
        &t.path().join("veri"),
        Box::new(FakeTrash::new(t.path())),
        Box::new(SafetyPolicy::for_current_user),
    )
    .unwrap()
    .with_apps(vec![Box::new(Fixed(vec![rec]))]);
    a.apps();
    let ids = ["hkcu:a".to_string(), "yok".into(), png.display().to_string()];
    let got = a.icons(IconKind::App, &ids);
    assert!(got[0].as_deref().is_some_and(|u| u.starts_with("data:image/png;base64,")));
    assert_eq!(&got[1..], [None, None], "listelenmeyen kimlik veya yol okunmaz");
    let _ = Path::new("");
}
