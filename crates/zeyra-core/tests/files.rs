//! Büyük Dosyalar, Kopyalar ve Disk Haritası: uygulama katmanı, sahte disk ve sahte çöple.
mod common;
use common::*;
use std::fs;
use std::path::Path;
use zeyra_core::app::{App, DiskView};
use zeyra_core::engine::CollisionChoice;
use zeyra_core::settings::Settings;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{CoreError, Outcome};

const MB: usize = 1 << 20;

fn setup() -> (World, App, DiskView) {
    let w = world();
    fs::remove_dir_all(w.home.join("proje")).unwrap();
    let base = w.policy();
    let policy = move |excluded| zeyra_core::safety::SafetyPolicy { excluded, ..base.clone() };
    let disk = w.root.join("disk");
    fs::create_dir_all(&disk).unwrap();
    let a = App::open(&w.root.join("veri"), Box::new(FakeTrash::new(&w.root)), Box::new(policy)).unwrap();
    let d = DiskView {
        mount: disk.display().to_string(),
        label: String::new(),
        total_bytes: 1 << 40,
        free_bytes: 1 << 39,
    };
    (w, a, d)
}

fn put(d: &DiskView, rel: &str, len: usize, fill: u8) -> std::path::PathBuf {
    let p = Path::new(&d.mount).join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, vec![fill; len]).unwrap();
    p
}

fn index(a: &App, d: &DiskView) {
    a.build_index(std::slice::from_ref(d), false, &|_| {});
}

#[test]
fn large_files_are_sorted_and_can_be_undone() {
    let (_w, a, d) = setup();
    let big = put(&d, "V/film.mkv", 80 * MB, 1);
    put(&d, "V/orta.mkv", 60 * MB, 2);
    put(&d, "V/küçük.mkv", 10 * MB, 3);
    index(&a, &d);
    let l = a.large_files();
    assert_eq!(l.files.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["film.mkv", "orta.mkv"]);
    let rep = a.clean(&l.scan_id, &[l.files[0].id.clone()], &mut |_, _| {}).unwrap();
    assert!(!big.exists());
    assert_eq!(a.large_files().files.len(), 1);
    a.restore(rep.op, CollisionChoice::Skip).unwrap();
    assert!(big.exists());
    assert_eq!(a.large_files().files.len(), 2, "geri alınan dosya yeniden listelenir");
}

#[test]
fn excluded_files_are_not_offered() {
    let (_w, a, d) = setup();
    put(&d, "gizli/film.mkv", 60 * MB, 1);
    put(&d, "gizli/kopya.mkv", 60 * MB, 1);
    a.save_settings(Settings { excluded: vec![Path::new(&d.mount).join("gizli")], ..Default::default() })
        .unwrap();
    index(&a, &d);
    assert!(a.large_files().files.is_empty());
    a.find_duplicates(&|_, _| {}).unwrap();
    assert!(a.duplicates().groups.is_empty());
}

#[test]
fn duplicates_are_content_files_outside_hidden_folders() {
    let (_w, a, d) = setup();
    for f in ["F/a.jpg", "Yedek/a (1).jpg", ".gizli/a.jpg"] {
        put(&d, f, 2 * MB, 5);
    }
    for f in ["P/a.dat", "P/b.dat"] {
        put(&d, f, 2 * MB, 6);
    }
    index(&a, &d);
    a.find_duplicates(&|_, _| {}).unwrap();
    let dup = a.duplicates();
    assert_eq!(dup.groups.len(), 1);
    let g = &dup.groups[0];
    assert_eq!(g.files.len(), 2);
    // Arayüz yanlışlıkla hepsini gönderse bile biri kalır.
    let ids: Vec<_> = g.files.iter().map(|f| f.id.clone()).collect();
    let rep = a.clean(&dup.scan_id, &ids, &mut |_, _| {}).unwrap();
    assert_eq!(rep.results.iter().filter(|r| r.outcome == Outcome::Trashed).count(), 1);
    assert!(a.duplicates().groups.is_empty());
}

#[test]
fn map_lists_opens_and_trashes() {
    let (_w, a, d) = setup();
    put(&d, "Foto/2020/a.jpg", 3 * MB, 1);
    put(&d, "Foto/b.jpg", 2 * MB, 1);
    put(&d, "kök.zip", MB, 1);
    assert_eq!(a.map_list(&d.mount, 0).unwrap_err(), CoreError::ScanExpired);
    index(&a, &d);
    let root = a.map_list(&d.mount, 0).unwrap();
    assert_eq!(root.entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["Foto", "kök.zip"]);
    let foto = a.map_list(&d.mount, root.entries[0].dir.unwrap()).unwrap();
    assert_eq!(foto.trail.iter().map(|t| t.name.as_str()).collect::<Vec<_>>().last(), Some(&"Foto"));
    assert_eq!(foto.bytes, root.entries[0].bytes);
    let pick = a.map_pick(&foto.entries[0].id).unwrap();
    assert_eq!(pick.item.label, "2020");
    a.clean(&pick.scan_id, &[pick.item.id], &mut |_, _| {}).unwrap();
    let after = a.map_list(&d.mount, 0).unwrap();
    assert!(after.entries[0].bytes <= root.entries[0].bytes - 3 * MB as u64, "{after:?}");
    assert_eq!(a.map_list(&d.mount, root.entries[0].dir.unwrap()).unwrap().entries.len(), 1);
}

#[test]
fn map_refuses_programs_and_stale_ids() {
    let (_w, a, d) = setup();
    put(&d, "Oyun/steamapps/common/x.pak", MB, 1);
    put(&d, "f.zip", MB, 1);
    index(&a, &d);
    let oyun = a.map_list(&d.mount, 0).unwrap();
    let f = oyun.entries.iter().find(|e| e.name == "f.zip").unwrap().id.clone();
    let inside =
        a.map_list(&d.mount, oyun.entries.iter().find(|e| e.name == "Oyun").unwrap().dir.unwrap()).unwrap();
    assert!(inside.entries[0].protected);
    assert_eq!(a.map_pick(&inside.entries[0].id).unwrap_err(), CoreError::NotAllowed);
    assert_eq!(a.map_pick(&f).unwrap_err(), CoreError::ScanExpired, "eski listenin kimliği geçmez");
}

#[test]
fn folder_holding_a_game_library_is_protected_too() {
    let (_w, a, d) = setup();
    put(&d, "Oyun/steamapps/common/x.pak", MB, 1);
    index(&a, &d);
    let root = a.map_list(&d.mount, 0).unwrap();
    assert!(root.entries[0].protected);
    assert_eq!(a.map_pick(&root.entries[0].id).unwrap_err(), CoreError::NotAllowed);
}

#[test]
fn folder_deleted_behind_our_back_disappears() {
    let (_w, a, d) = setup();
    let p = put(&d, "Foto/a.jpg", 2 * MB, 1);
    index(&a, &d);
    let root = a.map_list(&d.mount, 0).unwrap();
    fs::remove_dir_all(p.parent().unwrap()).unwrap();
    assert!(a.map_pick(&root.entries[0].id).is_err());
    assert!(a.map_list(&d.mount, 0).unwrap().entries.is_empty());
}

#[cfg(windows)]
#[test]
fn virtual_memory_file_is_protected() {
    let (_w, a, d) = setup();
    put(&d, "pagefile.sys", MB, 1);
    index(&a, &d);
    assert!(a.map_list(&d.mount, 0).unwrap().entries[0].protected);
}

#[test]
fn copies_inside_projects_are_left_alone() {
    let (_w, a, d) = setup();
    for f in ["site/public/logo.png", "site/dist/logo.png", "sunucu/kaynak/html/logo.png", "Foto/logo.png"] {
        put(&d, f, 2 * MB, 9);
    }
    put(&d, "site/package.json", 10, 1);
    put(&d, "sunucu/kaynak/fxmanifest.lua", 10, 1);
    index(&a, &d);
    a.find_duplicates(&|_, _| {}).unwrap();
    assert!(a.duplicates().groups.is_empty());
}

fn pick_err(a: &App, d: &DiskView, name: &str) -> Option<CoreError> {
    let root = a.map_list(&d.mount, 0).unwrap();
    let e = root.entries.iter().find(|e| e.name == name).unwrap_or_else(|| panic!("{name} listede yok"));
    let err = a.map_pick(&e.id).err();
    assert_eq!(
        e.protected,
        err == Some(CoreError::NotAllowed),
        "{name}: liste ile çekirdek aynı şeyi söylemeli"
    );
    err
}

#[test]
fn same_file_seen_through_two_mounts_is_not_a_copy() {
    let (w, a, d) = setup();
    let only = put(&d, "Foto/tek.jpg", 2 * MB, 3);
    let second = w.root.join("ikinci-baglama");
    link_dir(Path::new(&d.mount), &second);
    let twin = DiskView { mount: second.display().to_string(), ..d.clone() };
    a.build_index(&[d, twin], false, &|_| {});
    a.find_duplicates(&|_, _| {}).unwrap();
    assert!(a.duplicates().groups.is_empty());
    assert!(only.exists());
}

#[test]
fn programs_and_profiles_are_protected_on_every_disk() {
    let (_w, a, d) = setup();
    for f in [
        "Oyunlar/Program Files/X/a.bin",
        "Eski/Windows/System32/a.bin",
        "Yedek/ali/AppData/a.bin",
        "Users/ali/a.bin",
    ] {
        put(&d, f, MB, 1);
    }
    put(&d, "Belgelerim/a.bin", MB, 1);
    index(&a, &d);
    if cfg!(windows) {
        for name in ["Oyunlar", "Eski", "Yedek", "Users"] {
            assert_eq!(pick_err(&a, &d, name), Some(CoreError::NotAllowed), "{name}");
        }
    }
    assert_eq!(pick_err(&a, &d, "Belgelerim"), None);
}

#[test]
fn library_added_after_indexing_is_still_protected() {
    let (_w, a, d) = setup();
    put(&d, "Depo/a.bin", MB, 1);
    index(&a, &d);
    let root = a.map_list(&d.mount, 0).unwrap();
    put(&d, "Depo/steamapps/b.bin", MB, 1);
    assert_eq!(a.map_pick(&root.entries[0].id).unwrap_err(), CoreError::NotAllowed);
}

#[test]
fn restored_folder_returns_to_the_map() {
    let (_w, a, d) = setup();
    put(&d, "Foto/a.jpg", 2 * MB, 1);
    index(&a, &d);
    let before = a.map_list(&d.mount, 0).unwrap();
    let pick = a.map_pick(&before.entries[0].id).unwrap();
    let op = a.clean(&pick.scan_id, &[pick.item.id], &mut |_, _| {}).unwrap().op;
    assert!(a.map_list(&d.mount, 0).unwrap().entries.is_empty());
    a.restore(op, CollisionChoice::Skip).unwrap();
    let after = a.map_list(&d.mount, 0).unwrap();
    assert_eq!((after.bytes, after.entries.len()), (before.bytes, 1));
}

#[test]
fn warnings_before_moving() {
    use zeyra_core::files::MoveWarning;
    let (_w, a, d) = setup();
    put(&d, "F/a.mkv", 60 * MB, 4);
    put(&d, "G/b.mkv", 60 * MB, 4);
    put(&d, "Dropbox/c.mkv", 70 * MB, 5);
    index(&a, &d);
    a.find_duplicates(&|_, _| {}).unwrap();
    let l = a.large_files();
    let id = |name: &str| l.files.iter().find(|f| f.name == name).unwrap().id.clone();
    assert_eq!(a.move_warnings(&l.scan_id, &[id("a.mkv")]), []);
    // İkisi birden seçilirse geriye kopya kalmaz.
    assert_eq!(a.move_warnings(&l.scan_id, &[id("a.mkv"), id("b.mkv")]), [MoveWarning::NoCopyLeft]);
    assert_eq!(a.move_warnings(&l.scan_id, &[id("c.mkv")]), [MoveWarning::Synced]);
    if cfg!(windows) {
        put(&d, "Araç/p.exe", MB, 1);
        put(&d, "Araç/p.dll", MB, 1);
        a.build_index(std::slice::from_ref(&d), true, &|_| {});
        let e = a.map_list(&d.mount, 0).unwrap().entries.into_iter().find(|e| e.name == "Araç").unwrap();
        let pick = a.map_pick(&e.id).unwrap();
        assert_eq!(a.move_warnings(&pick.scan_id, &[pick.item.id]), [MoveWarning::Program]);
    }
}

#[cfg(windows)]
#[test]
fn file_that_moved_to_the_cloud_is_neither_read_nor_offered() {
    let (_w, a, d) = setup();
    let files = [put(&d, "F/a.mkv", 60 * MB, 4), put(&d, "F/b.mkv", 60 * MB, 4)];
    index(&a, &d);
    for f in files {
        let arg = f.to_string_lossy().replace('/', "\\");
        assert!(std::process::Command::new("attrib").args(["+O", &arg]).status().unwrap().success());
    }
    a.find_duplicates(&|_, _| {}).unwrap();
    assert!(a.duplicates().groups.is_empty());
    assert!(a.large_files().files.is_empty());
}

#[cfg(windows)]
#[test]
fn unreadable_folder_is_shown_and_not_moved() {
    let (_w, a, d) = setup();
    put(&d, "Kutu/a.bin", MB, 1);
    put(&d, "Kutu/kapali/b.bin", MB, 1);
    let closed = Path::new(&d.mount).join("Kutu").join("kapali");
    let acl = |args: &[&str]| std::process::Command::new("icacls").arg(&closed).args(args).output().unwrap();
    let me = std::env::var("USERNAME").unwrap();
    acl(&["/deny", &format!("{me}:(RD)")]);
    index(&a, &d);
    let root = a.map_list(&d.mount, 0).unwrap();
    let inside = a.map_list(&d.mount, root.entries[0].dir.unwrap()).unwrap();
    let pick = a.map_pick(&root.entries[0].id).map(|_| ());
    acl(&["/remove:d", &me]);
    assert!(inside.entries.iter().any(|e| e.name == "kapali" && e.unreadable), "{inside:?}");
    let _ = pick; // eski listenin kimliği; aşağıda yeniden denenir
    acl(&["/deny", &format!("{me}:(RD)")]);
    let root = a.map_list(&d.mount, 0).unwrap();
    let pick = a.map_pick(&root.entries[0].id).map(|_| ());
    acl(&["/remove:d", &me]);
    assert_eq!(pick.unwrap_err(), CoreError::PartlyUnreadable);
}
