mod common;
use common::*;
use std::fs;
use std::path::Path;
use zeyra_core::scan::CancelToken;
use zeyra_core::usage::{complete, measure, UsageKind::*, UsagePart};

const KB8: u64 = 8192;

fn put(root: &Path, rel: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, vec![7u8; KB8 as usize]).unwrap();
}

fn of(parts: &[UsagePart], kind: zeyra_core::usage::UsageKind) -> u64 {
    parts.iter().find(|p| p.kind == kind).map_or(0, |p| p.bytes / KB8)
}

/// Sahte bir disk: kökü geçici klasör, ev klasörü onun içinde.
fn disk() -> (tempfile::TempDir, std::path::PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(d.path()).unwrap();
    (d, root)
}

#[test]
fn files_are_split_by_kind() {
    let (_d, root) = disk();
    let home = root.join("ev/ben");
    let system: &[&str] =
        if cfg!(windows) { &["Windows/a.jpg", "pagefile.sys"] } else { &["usr/lib/a.jpg", "boot/vmlinuz"] };
    let apps: &[&str] = if cfg!(windows) {
        &["Program Files/X/film.mp4", "ev/ben/AppData/Local/Programs/Y/y.exe", "Oyun/steamapps/common/z.pak"]
    } else {
        &["opt/X/film.mp4", "ev/ben/.local/share/flatpak/y", "Oyun/steamapps/common/z.pak"]
    };
    let app_data: &[&str] =
        if cfg!(windows) { &["ev/ben/AppData/Roaming/X/a.pdf"] } else { &["ev/ben/.config/X/a.pdf"] };
    for f in system.iter().chain(apps).chain(app_data) {
        put(&root, f);
    }
    for f in ["kod/p/node_modules/q/logo.png", "kod/p/.git/pack", "ev/ben/.cargo/registry/a.zip"] {
        put(&root, f);
    }
    for f in
        ["ev/ben/R/a.JPG", "ev/ben/R/b.heic", "V/c.mkv", "M/d.flac", "B/e.docx", "B/f.pdf", "I/g.zip", "I/h"]
    {
        put(&root, f);
    }
    let parts = measure(&root, &home, &CancelToken::new(), &|_| {}).unwrap();
    let got = [System, Apps, AppData, Developer, Photos, Videos, Music, Documents, Archives, Other]
        .map(|k| of(&parts, k));
    assert_eq!(got, [2, 3, 1, 3, 2, 1, 1, 2, 1, 1], "{parts:?}");
}

#[test]
fn folder_name_alone_is_not_a_system_folder() {
    // Yalnızca diskin kökündeki "Windows" sistemdir.
    let (_d, root) = disk();
    put(&root, "ev/ben/Windows/usr/a.jpg");
    let parts = measure(&root, &root.join("ev/ben"), &CancelToken::new(), &|_| {}).unwrap();
    assert_eq!((of(&parts, Photos), of(&parts, System)), (1, 0));
}

#[test]
fn links_are_not_followed_and_cancel_stops() {
    let w = world();
    put(&w.system, "büyük.mkv");
    let root = w.root.join("disk");
    fs::create_dir_all(&root).unwrap();
    link_dir(&w.system, &root.join("bag"));
    let parts = measure(&root, &root.join("yok"), &CancelToken::new(), &|_| {}).unwrap();
    assert!(parts.is_empty(), "{parts:?}");
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(measure(&root, &root, &cancel, &|_| {}).is_none());
}

#[test]
fn unreadable_space_is_shown_and_total_never_exceeds_used() {
    let part = |kind, bytes| UsagePart { kind, bytes };
    let parts = complete(vec![part(System, 40), part(Videos, 10)], 70);
    assert_eq!(parts, [part(System, 40), part(Videos, 10), part(Unmeasured, 20)]);
    // Sistem klasöründeki hard link'ler iki kez sayılabilir.
    let parts = complete(vec![part(System, 40), part(Videos, 10)], 35);
    assert_eq!(parts, [part(System, 25), part(Videos, 10)]);
}
