mod common;
use common::*;
use std::fs;
use std::path::Path;
use zeyra_core::index::{complete, index_disk, UsageKind::*, UsagePart};
use zeyra_core::scan::CancelToken;

const KB8: u64 = 8192;

fn put(root: &Path, rel: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, vec![7u8; KB8 as usize]).unwrap();
}

fn of(parts: &[UsagePart], kind: zeyra_core::index::UsageKind) -> u64 {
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
    let parts = index_disk(&root, &home, &CancelToken::new(), &|_, _| {}).unwrap().parts;
    let got = [System, Apps, AppData, Developer, Photos, Videos, Music, Documents, Archives, Other]
        .map(|k| of(&parts, k));
    assert_eq!(got, [2, 3, 1, 3, 2, 1, 1, 2, 1, 1], "{parts:?}");
}

#[test]
fn folder_name_alone_is_not_a_system_folder() {
    // Yalnızca diskin kökündeki "Windows" sistemdir.
    let (_d, root) = disk();
    put(&root, "ev/ben/Windows/usr/a.jpg");
    let parts = index_disk(&root, &root.join("ev/ben"), &CancelToken::new(), &|_, _| {}).unwrap().parts;
    assert_eq!((of(&parts, Photos), of(&parts, System)), (1, 0));
}

#[test]
fn links_are_not_followed_and_cancel_stops() {
    let w = world();
    put(&w.system, "büyük.mkv");
    let root = w.root.join("disk");
    fs::create_dir_all(&root).unwrap();
    link_dir(&w.system, &root.join("bag"));
    let parts = index_disk(&root, &root.join("yok"), &CancelToken::new(), &|_, _| {}).unwrap().parts;
    assert!(parts.is_empty(), "{parts:?}");
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(index_disk(&root, &root, &cancel, &|_, _| {}).is_none());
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

fn big(root: &Path, rel: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, vec![7u8; 1 << 20]).unwrap();
}

#[test]
fn tree_knows_sizes_and_paths() {
    let (_d, root) = disk();
    put(&root, "a/b/c/1");
    put(&root, "a/b/2");
    put(&root, "a/3");
    put(&root, "4");
    let tree = index_disk(&root, &root.join("yok"), &CancelToken::new(), &|_, _| {}).unwrap().tree;
    let child = |id, name: &str| tree.dirs(id).find(|&c| tree.name(c) == name).unwrap();
    let a = child(0, "a");
    let b = child(a, "b");
    assert_eq!([tree.bytes(0), tree.bytes(a), tree.bytes(b)].map(|n| n / KB8), [4, 3, 2]);
    assert_eq!(tree.path(b), root.join("a/b"));
    assert_eq!(tree.parent(b), Some(a));
    assert_eq!(tree.parent(0), None);
}

#[test]
fn only_the_users_own_files_are_collected() {
    let (_d, root) = disk();
    let home = root.join("ev/ben");
    for f in ["V/film.mkv", "ev/ben/Belgeler/b.pdf", "Oyun/steamapps/x.pak", "kod/node_modules/y.zip"] {
        big(&root, f);
    }
    big(&root, if cfg!(windows) { "Windows/w.iso" } else { "usr/w.iso" });
    big(&root, if cfg!(windows) { "ev/ben/AppData/v.mp4" } else { "ev/ben/.config/v.mp4" });
    put(&root, "V/küçük.mkv");
    if cfg!(windows) {
        // Taşınabilir program: kendi klasöründe .exe ve .dll.
        for f in ["Araç/p.exe", "Araç/p.dll", "Araç/veri/doku.png"] {
            big(&root, f);
        }
    }
    let mut files: Vec<_> = index_disk(&root, &home, &CancelToken::new(), &|_, _| {})
        .unwrap()
        .files
        .into_iter()
        .map(|f| f.path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();
    files.sort();
    assert_eq!(files, ["V/film.mkv", "ev/ben/Belgeler/b.pdf"]);
}

#[test]
fn downloads_with_installers_is_not_a_program() {
    let (_d, root) = disk();
    let home = root.join("ev/ben");
    for f in ["ev/ben/Downloads/a.exe", "ev/ben/Downloads/b.dll", "ev/ben/Downloads/c.zip"] {
        big(&root, f);
    }
    assert_eq!(index_disk(&root, &home, &CancelToken::new(), &|_, _| {}).unwrap().files.len(), 3);
}

#[test]
fn project_or_program_directly_in_home_is_recognised() {
    let (_d, root) = disk();
    let home = root.join("ev/ben");
    big(&root, "ev/ben/site/public/logo.png");
    put(&root, "ev/ben/site/package.json");
    big(&root, "ev/ben/dal/a.png");
    fs::write(root.join("ev/ben/dal/.git"), "gitdir: x").unwrap();
    big(&root, "ev/ben/Downloads/a.png");
    put(&root, "ev/ben/Downloads/package.json");
    if cfg!(windows) {
        for f in [
            "ev/ben/conda/p.exe",
            "ev/ben/conda/p.dll",
            "ev/ben/conda/veri.zip",
            "O/Oyun.exe",
            "O/Oyun/Content/a.pak",
        ] {
            big(&root, f);
        }
    }
    let mut files: Vec<_> = index_disk(&root, &home, &CancelToken::new(), &|_, _| {})
        .unwrap()
        .files
        .into_iter()
        .map(|f| (f.path.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned(), f.in_project))
        .collect();
    files.sort();
    let want = [("Downloads", false), ("dal", true), ("public", true)];
    assert_eq!(files, want.map(|(n, p)| (n.to_string(), p)));
}

#[test]
fn files_read_are_counted() {
    let (_d, root) = disk();
    for f in ["a/1.txt", "a/b/2.txt", "3.txt"] {
        put(&root, f);
    }
    let index = index_disk(&root, &root.join("ev"), &CancelToken::new(), &|_, _| {}).unwrap();
    assert_eq!(index.files_read, 3);
}

#[test]
fn old_usage_without_file_count_reads() {
    let json = r#"{"mount":"C:\\","parts":[],"finished":true,"measuredAt":5}"#;
    let u: zeyra_core::index::DiskUsage = serde_json::from_str(json).unwrap();
    assert_eq!(u.files, 0);
}
