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
