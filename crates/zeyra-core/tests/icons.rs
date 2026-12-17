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

// DisplayIcon yalnızca Windows kayıt defterinde vardır; sürücü harfli yollar Linux'ta göreli sayılır.
#[cfg(windows)]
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

/// Saydam zemin üzerinde beyaz çizilmiş logo, beyaz arka planda görünsün diye renkli bir karoya oturtulur.
#[test]
fn light_glyph_gets_a_plate() {
    use base64::Engine;
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("beyaz.png");
    let mut rgba = vec![0u8; 8 * 8 * 4];
    for px in rgba.chunks_mut(4).take(20) {
        px.copy_from_slice(&[255, 255, 255, 255]);
    }
    let mut buf = Vec::new();
    {
        let mut e = png::Encoder::new(&mut buf, 8, 8);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&rgba).unwrap();
    }
    fs::write(&p, &buf).unwrap();
    let url = render(&IconSource::Image(p)).unwrap();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(url.strip_prefix("data:image/png;base64,").unwrap())
        .unwrap();
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut out = vec![0; dec.output_buffer_size().unwrap()];
    dec.next_frame(&mut out).unwrap();
    let last = &out[out.len() - 4..];
    assert_eq!(last[3], 255, "saydam yer karo rengiyle doldu");
    assert_ne!(&last[..3], &[255, 255, 255]);
}

/// Store logoları çoğu zaman gri tonlu ve alfalı PNG'dir.
#[test]
fn light_grayscale_glyph_gets_a_plate() {
    use base64::Engine;
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("gri.png");
    let mut ga = vec![0u8; 8 * 8 * 2];
    for px in ga.chunks_mut(2).take(20) {
        px.copy_from_slice(&[255, 255]);
    }
    let mut buf = Vec::new();
    {
        let mut e = png::Encoder::new(&mut buf, 8, 8);
        e.set_color(png::ColorType::GrayscaleAlpha);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&ga).unwrap();
    }
    fs::write(&p, &buf).unwrap();
    let url = render(&IconSource::Image(p)).unwrap();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(url.strip_prefix("data:image/png;base64,").unwrap())
        .unwrap();
    let dec = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    assert_eq!(dec.info().color_type, png::ColorType::Rgba, "karoya oturtulmuş renkli resim");
}

/// Ölçekli ekranlarda simge 40 veya 48 px gelir; kırpılmaz, 32 px'e küçültülür.
#[test]
fn larger_icons_are_scaled_not_cropped() {
    use zeyra_core::icons::scale_rgba;
    let n = 48usize;
    let mut src = vec![0u8; n * n * 4];
    // Sağ alt çeyrek kırmızı.
    for y in n / 2..n {
        for x in n / 2..n {
            src[(y * n + x) * 4..][..4].copy_from_slice(&[255, 0, 0, 255]);
        }
    }
    let out = scale_rgba(&src, n as u32, 32);
    assert_eq!(out.len(), 32 * 32 * 4);
    assert_eq!(&out[(31 * 32 + 31) * 4..][..4], &[255, 0, 0, 255], "sağ alt köşe korunur");
    assert_eq!(out[3], 0, "sol üst boş kalır");
}

#[test]
fn network_paths_are_not_icons() {
    assert_eq!(parse_display_icon(r"\\sunucu\pay\x.ico"), None);
    assert_eq!(parse_display_icon(r#""\\sunucu\pay\x.exe",0"#), None);
}

#[test]
fn file_uri_decoding_never_panics() {
    use zeyra_core::icons::decode_file_uri;
    assert_eq!(
        decode_file_uri("file:///C:/Program%20Files/%C3%A7/a.png"),
        Some(PathBuf::from(r"C:\Program Files\ç\a.png"))
    );
    assert_eq!(decode_file_uri("file:///C:/a%çb.png"), Some(PathBuf::from(r"C:\a%çb.png")));
    assert_eq!(decode_file_uri("file:///C:/a%2"), Some(PathBuf::from(r"C:\a%2")));
    assert_eq!(decode_file_uri("file:///C:/a%41"), Some(PathBuf::from(r"C:\aA")));
    assert_eq!(decode_file_uri("file://sunucu/pay/a.png"), None, "ağ yolu");
    assert_eq!(decode_file_uri("https://x/a.png"), None);
}

fn write_png(p: &Path, side: u32, rgb: [u8; 3]) {
    let rgba: Vec<u8> = (0..side * side).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
    let mut buf = Vec::new();
    {
        let mut e = png::Encoder::new(&mut buf, side, side);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&rgba).unwrap();
    }
    fs::write(p, &buf).unwrap();
}

fn decoded(url: &str) -> (u32, Vec<u8>) {
    use base64::Engine;
    let b64 = url.strip_prefix("data:image/png;base64,").unwrap();
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).unwrap();
    let mut r = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size().unwrap()];
    let info = r.next_frame(&mut buf).unwrap();
    (info.width, buf[..4].to_vec())
}

#[test]
fn large_image_icons_are_shrunk() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("buyuk.png");
    write_png(&p, 256, [200, 30, 30]);
    let url = render(&IconSource::Image(p)).unwrap();
    assert_eq!(decoded(&url).0, 64, "arayüz en çok 30 px gösterir; 64 px yüksek çözünürlüğe yeter");
}

#[test]
fn icon_cache_follows_a_changed_file() {
    let t = tempfile::tempdir().unwrap();
    let png = t.path().join("a.png");
    write_png(&png, 8, [200, 30, 30]);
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
    let id = ["hkcu:a".to_string()];
    let first = a.icons(IconKind::App, &id)[0].clone().unwrap();
    // Uygulama güncellendi, simgesi değişti; liste yeniden okununca yeni simge gelir.
    write_png(&png, 8, [30, 30, 200]);
    a.apps();
    let second = a.icons(IconKind::App, &id)[0].clone().unwrap();
    assert_ne!(decoded(&first).1, decoded(&second).1);
}

/// Başlangıç klasöründeki kısayolların simgesi; kabuk kısayolu çözmek için COM ister.
#[cfg(windows)]
#[test]
fn shortcut_icon_renders_on_a_fresh_thread() {
    let t = tempfile::tempdir().unwrap();
    let lnk = t.path().join("not.lnk");
    let target = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap()).join(r"System32\notepad.exe");
    let script = format!(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); $s.TargetPath='{}'; $s.Save()",
        lnk.display(),
        target.display()
    );
    let ok =
        std::process::Command::new("powershell").args(["-NoProfile", "-Command", &script]).status().unwrap();
    assert!(ok.success() && lnk.exists());
    // Tauri komutları COM'u başlatmamış iş parçacıklarında çalışır.
    let got = std::thread::spawn(move || render(&IconSource::File { path: lnk, index: 0 })).join().unwrap();
    assert!(got.is_some_and(|u| u.starts_with("data:image/png;base64,")));
}
