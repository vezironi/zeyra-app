//! Tarayıcı geçmişi ve çerezleri; sahte profillerle, gerçek tarayıcılara dokunmadan.
mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::app::App;
use zeyra_core::engine::CollisionChoice;
use zeyra_core::privacy::PrivacyDirs;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{Category, Outcome, Reason, Safety};

fn put(p: PathBuf, body: &str) -> PathBuf {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, body).unwrap();
    p
}

fn setup(w: &World, running: Vec<String>) -> (App, PathBuf, PathBuf) {
    let chrome = w.appdata.join("Google/Chrome/User Data");
    let firefox = w.appdata.join("Mozilla/Firefox/Profiles");
    let base = w.policy();
    let policy = move |excluded| zeyra_core::safety::SafetyPolicy { excluded, ..base.clone() };
    let a = App::open(&w.root.join("veri"), Box::new(FakeTrash::new(&w.root)), Box::new(policy))
        .unwrap()
        .with_privacy_dirs(PrivacyDirs {
            chromium: vec![("Chrome".into(), chrome.clone())],
            firefox: vec![firefox.clone()],
        })
        .with_process_probe(Box::new(move || running.clone()));
    (a, chrome.join("Default"), firefox.join("abc.default"))
}

fn names(a: &App) -> Vec<String> {
    let mut v: Vec<String> = a
        .privacy_scan()
        .items
        .iter()
        .map(|i| Path::new(&i.display_path).file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn finds_only_allowed_files() {
    let w = world();
    let (a, chrome, _) = setup(&w, vec![]);
    for f in [
        "History",
        "History-journal",
        "Visited Links",
        "Network/Cookies",
        "Bookmarks",
        "Login Data",
        "Preferences",
        "Web Data",
    ] {
        put(chrome.join(f), "x");
    }
    assert_eq!(names(&a), ["Cookies", "History", "History-journal", "Visited Links"]);
    let s = a.privacy_scan();
    let cookie = s.items.iter().find(|i| i.display_path.ends_with("Cookies")).unwrap();
    assert_eq!(cookie.category, Category::BrowserCookies);
    assert_eq!(cookie.label, "Chrome, Default");
    assert!(s
        .items
        .iter()
        .filter(|i| i.display_path.contains("History"))
        .all(|i| i.category == Category::BrowserHistory));
}

#[test]
fn firefox_cookies_only() {
    let w = world();
    let (a, _, ff) = setup(&w, vec![]);
    for f in [
        "cookies.sqlite",
        "cookies.sqlite-wal",
        "places.sqlite",
        "key4.db",
        "logins.json",
        "sessionstore.jsonlz4",
    ] {
        put(ff.join(f), "x");
    }
    assert_eq!(names(&a), ["cookies.sqlite", "cookies.sqlite-wal"]);
}

#[test]
fn nothing_preselected_and_review() {
    let w = world();
    let (a, chrome, _) = setup(&w, vec![]);
    put(chrome.join("History"), "x");
    assert!(a.privacy_scan().items.iter().all(|i| i.safety == Safety::Review));
}

#[test]
fn running_browser_blocks() {
    let w = world();
    let (a, chrome, ff) = setup(&w, vec!["chrome.exe".into()]);
    put(chrome.join("History"), "x");
    put(ff.join("cookies.sqlite"), "x");
    let s = a.privacy_scan();
    let by = |part: &str| s.items.iter().find(|i| i.display_path.contains(part)).unwrap().blocked_by.clone();
    assert_eq!(by("History"), Some("Chrome".into()));
    assert_eq!(by("cookies.sqlite"), None);
}

#[test]
fn opened_after_scan_is_skipped() {
    let w = world();
    let (a, chrome, _) = setup(&w, vec![]);
    let h = put(chrome.join("History"), "x");
    let s = a.privacy_scan();
    let a = a.with_process_probe(Box::new(|| vec!["chrome".into()]));
    let rep = a.clean(&s.scan_id, &[s.items[0].id.clone()], &mut |_, _| {}).unwrap();
    assert_eq!(rep.results[0].outcome, Outcome::Skipped(Reason::Blocked));
    assert!(h.exists());
}

#[test]
fn moves_and_restores() {
    let w = world();
    let (a, _, ff) = setup(&w, vec![]);
    let c = put(ff.join("cookies.sqlite"), "çerezler");
    let s = a.privacy_scan();
    let rep = a.clean(&s.scan_id, &[s.items[0].id.clone()], &mut |_, _| {}).unwrap();
    assert!(!c.exists());
    a.restore(rep.op, CollisionChoice::Skip).unwrap();
    assert_eq!(fs::read_to_string(&c).unwrap(), "çerezler");
}

#[test]
fn linked_profile_not_followed() {
    let w = world();
    let (a, chrome, _) = setup(&w, vec![]);
    let real = w.root.join("baska-yer/Default");
    put(real.join("History"), "x");
    fs::create_dir_all(chrome.parent().unwrap()).unwrap();
    link_dir(&real, &chrome);
    assert!(a.privacy_scan().items.is_empty());
}

use zeyra_core::engine::RestoreOutcome;

fn moved(a: &App) -> i64 {
    let s = a.privacy_scan();
    let ids: Vec<String> = s.items.iter().map(|i| i.id.clone()).collect();
    a.clean(&s.scan_id, &ids, &mut |_, _| {}).unwrap().op
}

#[test]
fn undo_waits_for_the_browser_to_close() {
    let w = world();
    let (a, _, ff) = setup(&w, vec![]);
    let c = put(ff.join("cookies.sqlite"), "eski");
    let op = moved(&a);
    let a = a.with_process_probe(Box::new(|| vec!["firefox".into()]));
    let r = a.restore(op, CollisionChoice::Skip).unwrap();
    assert!(matches!(&r[0].outcome, RestoreOutcome::BrowserOpen(b) if b == "Firefox"), "{r:?}");
    assert!(!c.exists());
}

#[test]
fn database_files_come_back_together_or_not_at_all() {
    let w = world();
    let (a, _, ff) = setup(&w, vec![]);
    let c = put(ff.join("cookies.sqlite"), "eski");
    let wal = put(ff.join("cookies.sqlite-wal"), "eski-wal");
    let op = moved(&a);
    // Tarayıcı sonra yeni bir veritabanı oluşturdu.
    put(c.clone(), "yeni");
    let r = a.restore(op, CollisionChoice::RestoreAsCopy).unwrap();
    assert!(r.iter().all(|x| x.outcome == RestoreOutcome::Collision), "{r:?}");
    assert_eq!(fs::read_to_string(&c).unwrap(), "yeni");
    assert!(!wal.exists(), "eski günlük yeni veritabanının yanına konmaz");
    assert_eq!(fs::read_dir(&ff).unwrap().count(), 1, "kopya adıyla veritabanı bırakılmaz");
    fs::remove_file(&c).unwrap();
    let r = a.restore(op, CollisionChoice::Skip).unwrap();
    assert!(r.iter().all(|x| x.outcome == RestoreOutcome::Restored), "{r:?}");
    assert_eq!(fs::read_to_string(&wal).unwrap(), "eski-wal");
}
