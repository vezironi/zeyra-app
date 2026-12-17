//! Akıllı Bakım: özet ve tek onayla taşıma, sahte disk ve sahte çöple.
mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::app::{App, DiskView};
use zeyra_core::care::Amount;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{Safety, ScanItem};

const MB: u64 = 1 << 20;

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

fn put(d: &DiskView, rel: &str, len: u64, fill: u8) -> PathBuf {
    let p = Path::new(&d.mount).join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, vec![fill; len as usize]).unwrap();
    p
}

fn index(a: &App, d: &DiskView) {
    a.build_index(std::slice::from_ref(d), false, &|_| {});
}

fn with(path: &Path, safety: Safety) -> ScanItem {
    ScanItem { safety, ..item(path) }
}

fn amount(count: u32, bytes: u64) -> Amount {
    Amount { count, bytes }
}

#[test]
fn empty_before_anything_runs() {
    let (_w, a, _d) = setup();
    let s = a.care_summary();
    assert_eq!(s.scan_id, None);
    assert_eq!(s.duplicates, None);
    assert_eq!(s.large, None);
    assert_eq!(s.freeable_bytes, 0);
}

#[test]
fn safe_and_review_are_split() {
    let (w, a, _d) = setup();
    let safe = with(&w.file("a", "abc"), Safety::Safe);
    let review = with(&w.file("b", "abcde"), Safety::Review);
    let blocked =
        ScanItem { blocked_by: Some("chrome".into()), ..with(&w.file("c", "abcdefg"), Safety::Safe) };
    let scan = a.finish_scan(&a.begin_scan(), vec![safe, review, blocked]).unwrap();
    let s = a.care_summary();
    assert_eq!(s.scan_id, Some(scan));
    assert_eq!(s.safe, amount(1, 3));
    assert_eq!(s.review, amount(2, 12));
    assert_eq!(s.freeable_bytes, 15);
}

#[test]
fn kept_copy_is_not_counted() {
    let (_w, a, d) = setup();
    for f in ["F/a.jpg", "G/a.jpg", "H/a.jpg"] {
        put(&d, f, 2 * MB, 1);
    }
    index(&a, &d);
    a.find_duplicates(&|_, _| {}).unwrap();
    let s = a.care_summary();
    assert_eq!(s.duplicates, Some(amount(1, 4 * MB)));
    assert_eq!(s.freeable_bytes, 4 * MB);
}

#[test]
fn copy_inside_cleanup_item_counted_once() {
    let (_w, a, d) = setup();
    for f in ["F/a.jpg", "G/a.jpg", "H/a.jpg"] {
        put(&d, f, 2 * MB, 1);
    }
    index(&a, &d);
    a.find_duplicates(&|_, _| {}).unwrap();
    // H klasörü Temizlik'te de çıkıyor: oradaki kopya iki kez sayılmaz.
    let folder = with(&Path::new(&d.mount).join("H"), Safety::Review);
    a.finish_scan(&a.begin_scan(), vec![folder]).unwrap();
    let s = a.care_summary();
    assert_eq!(s.review, amount(1, 2 * MB));
    assert_eq!(s.freeable_bytes, 4 * MB, "H temizlenir, F ile G'den biri kalır");
}

#[test]
fn large_files_stay_out_of_total() {
    let (_w, a, d) = setup();
    put(&d, "V/film.mkv", 150 * MB, 1);
    put(&d, "V/kısa.mkv", 60 * MB, 2);
    index(&a, &d);
    let s = a.care_summary();
    assert_eq!(s.large, Some(amount(1, 150 * MB)), "varsayılan eşik 100 MB");
    assert_eq!(s.duplicates, None, "kopyalar aranmadı");
    assert_eq!(s.freeable_bytes, 0);
}

#[test]
fn summary_does_not_expire_open_lists() {
    let (_w, a, d) = setup();
    let big = put(&d, "V/film.mkv", 150 * MB, 1);
    index(&a, &d);
    let l = a.large_files();
    a.care_summary();
    a.clean(&l.scan_id, &[l.files[0].id.clone()], &mut |_, _| {}).unwrap();
    assert!(!big.exists());
}
