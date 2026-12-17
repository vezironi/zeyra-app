//! Akıllı Bakım: özet ve tek onayla taşıma, sahte disk ve sahte çöple.
mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::app::{App, DiskView};
use zeyra_core::care::Amount;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{CoreError, Outcome, Reason, Safety, ScanItem};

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
    let (fa, fb, fc) = (w.file("a", "abc"), w.file("b", "abcde"), w.file("c", "abcdefg"));
    let safe = with(&fa, Safety::Safe);
    let review = with(&fb, Safety::Review);
    let blocked = ScanItem { blocked_by: Some("chrome".into()), ..with(&fc, Safety::Safe) };
    let scan = a.finish_scan(&a.begin_scan(), vec![safe, review, blocked]).unwrap();
    let s = a.care_summary();
    assert_eq!(s.scan_id, Some(scan));
    assert_eq!(s.safe, amount(1, on_disk(&fa)));
    // Tarayıcı açıkken taşınamayan öğe ne incelemeye ne toplama girer; ayrı söylenir.
    assert_eq!(s.review, amount(1, on_disk(&fb)));
    assert_eq!(s.blocked, amount(1, on_disk(&fc)));
    assert_eq!(s.freeable_bytes, on_disk(&fa) + on_disk(&fb));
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

fn safe_scan(w: &World, a: &App) -> (String, Vec<PathBuf>) {
    let safe = w.file("önbellek/a", "abc");
    let review = w.file("geçici/b", "abcde");
    let gone = w.file("paket/c", "abcdefg");
    let items = vec![
        with(&safe, Safety::Safe),
        with(&review, Safety::Review),
        ScanItem { reversible: false, ..with(&gone, Safety::Safe) },
    ];
    (a.finish_scan(&a.begin_scan(), items).unwrap(), vec![safe, review, gone])
}

#[test]
fn moves_only_safe() {
    let (w, a, _d) = setup();
    let (scan, paths) = safe_scan(&w, &a);
    let rep = a.clean_safe(&scan, &mut |_, _| {}).unwrap();
    assert_eq!(rep.results.len(), 1);
    assert!(!paths[0].exists());
    assert!(paths[1].exists() && paths[2].exists(), "İncele ve geri alınamayan öğe yerinde kalır");
}

#[test]
fn moved_matches_summary() {
    let (w, a, _d) = setup();
    let (scan, _) = safe_scan(&w, &a);
    let s = a.care_summary();
    let rep = a.clean_safe(&scan, &mut |_, _| {}).unwrap();
    assert_eq!(s.safe.count as usize, rep.results.len());
    assert_eq!(s.safe.bytes, rep.trashed_bytes);
}

#[test]
fn browser_opened_after_scan_is_skipped() {
    let (w, a, _d) = setup();
    let a = a.with_process_probe(Box::new(|| vec!["chrome".into()]));
    let cache = w.file("tarayıcı/önbellek", "abc");
    let other = w.file("npm/önbellek", "abcd");
    let items = vec![
        ScanItem { owner: Some("Chrome".into()), ..with(&cache, Safety::Safe) },
        with(&other, Safety::Safe),
    ];
    let scan = a.finish_scan(&a.begin_scan(), items).unwrap();
    let rep = a.clean_safe(&scan, &mut |_, _| {}).unwrap();
    assert!(cache.exists() && !other.exists());
    let skipped = rep.results.iter().find(|r| r.display_path.contains("tarayıcı")).unwrap();
    assert_eq!(skipped.outcome, Outcome::Skipped(Reason::Blocked));
}

#[test]
fn stale_scan_is_rejected() {
    let (w, a, _d) = setup();
    let (scan, paths) = safe_scan(&w, &a);
    a.begin_scan();
    assert_eq!(a.clean_safe(&scan, &mut |_, _| {}).unwrap_err(), CoreError::ScanExpired);
    assert!(paths.iter().all(|p| p.exists()));
}

#[test]
fn other_slot_scan_is_rejected() {
    let (w, a, d) = setup();
    safe_scan(&w, &a);
    let big = put(&d, "V/film.mkv", 150 * MB, 1);
    index(&a, &d);
    let l = a.large_files();
    assert_eq!(a.clean_safe(&l.scan_id, &mut |_, _| {}).unwrap_err(), CoreError::ScanExpired);
    assert!(big.exists());
}

#[test]
fn cancelled_search_is_not_searched() {
    let (_w, a, d) = setup();
    for f in ["F/a.jpg", "G/a.jpg"] {
        put(&d, f, 2 * MB, 1);
    }
    index(&a, &d);
    a.find_duplicates(&|_, _| {}).unwrap();
    assert!(a.care_summary().duplicates.is_some());
    // İkinci arama yarıda kesilir: eski sonuç gösterilmez.
    assert_eq!(a.find_duplicates(&|_, _| a.cancel_duplicates()), Err(CoreError::Cancelled));
    assert_eq!(a.care_summary().duplicates, None);
}

#[test]
fn non_reversible_item_is_review_not_blocked() {
    // Linux paket önbelleği geri alınamaz ama tarayıcıyla ilgisi yok: incelemeye girer.
    let (w, a, _d) = setup();
    let f = w.file("apt", "abcd");
    let pkg = ScanItem { reversible: false, ..with(&f, Safety::Review) };
    a.finish_scan(&a.begin_scan(), vec![pkg]).unwrap();
    let s = a.care_summary();
    assert_eq!(s.blocked, amount(0, 0));
    assert_eq!(s.review, amount(1, on_disk(&f)));
    assert_eq!(s.freeable_bytes, on_disk(&f));
}
