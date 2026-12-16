mod common;
use common::*;
use std::sync::{Arc, Mutex};
use zeyra_core::engine::Engine;
use zeyra_core::history::{History, RecordState};
use zeyra_core::rules::syspkg::{PkgCache, PkgManager};
use zeyra_core::trash::FakeTrash;
use zeyra_core::{Category, CoreError, Outcome, Reason, Safety};

type Calls = Arc<Mutex<Vec<Vec<String>>>>;

/// Gerçek komut asla çalışmaz; `code` sıfırsa dosyayı siler gibi boşaltır.
fn cache(w: &World, code: i32) -> (PkgCache, Calls) {
    let deb = w.file("apt/archives/a.deb", "paket");
    w.file("apt/archives/lock", "kilit dosyası sayılmaz");
    let calls: Calls = Arc::default();
    let log = calls.clone();
    let cache = PkgCache::new(PkgManager::Apt, vec![w.home.join("apt")], move |argv| {
        log.lock().unwrap().push(argv.iter().map(|s| s.to_string()).collect());
        if code == 0 {
            std::fs::write(&deb, "").unwrap();
        }
        Ok(code)
    });
    (cache, calls)
}

fn engine(w: &World, code: i32) -> (Engine, Calls, String, String) {
    let (cache, calls) = cache(w, code);
    let item = cache.item().unwrap();
    assert_eq!(item.category, Category::SystemPackageCache);
    assert_eq!((item.safety, item.reversible, item.fingerprint.apparent), (Safety::Review, false, 5));
    let history = History::open(&w.root.join("h.db")).unwrap();
    let mut e =
        Engine::new(w.policy(), Box::new(FakeTrash::new(&w.root)), history).with_pkg_cache(Some(cache));
    let id = item.id.clone();
    let scan = e.register_scan(vec![item]);
    (e, calls, scan, id)
}

#[test]
fn argv_is_fixed() {
    assert_eq!(PkgManager::Apt.clean_argv(), ["pkexec", "/usr/bin/apt-get", "clean"]);
    assert_eq!(PkgManager::Dnf.clean_argv(), ["pkexec", "/usr/bin/dnf", "clean", "packages"]);
}

#[test]
fn success_reports_difference_once() {
    let w = world();
    let (mut e, calls, scan, id) = engine(&w, 0);
    assert!(e.clean_system_packages(&scan, &id).unwrap() >= 5);
    assert_eq!(*calls.lock().unwrap(), [["pkexec", "/usr/bin/apt-get", "clean"]]);
    assert_eq!(e.history().list(1).unwrap()[0].records[0].state, RecordState::Purged);
    assert_eq!(e.clean_system_packages(&scan, &id), Err(CoreError::ScanExpired));
    assert_eq!(calls.lock().unwrap().len(), 1);
}

#[test]
fn cancelled_auth_reports_failure() {
    let w = world();
    let (mut e, _, scan, id) = engine(&w, 126);
    assert_eq!(e.clean_system_packages(&scan, &id), Err(CoreError::Cancelled));
    assert_eq!(e.history().list(1).unwrap()[0].records[0].state, RecordState::Failed);
}

#[test]
fn normal_clean_rejects_it() {
    let w = world();
    let (mut e, calls, scan, id) = engine(&w, 0);
    let rep = e.clean(&scan, &[id], &mut |_, _| {}).unwrap();
    assert_eq!(rep.results[0].outcome, Outcome::Skipped(Reason::Blocked));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn ordinary_item_cannot_use_this_door() {
    let w = world();
    let (mut e, calls, _, _) = engine(&w, 0);
    let it = item(&w.file("a", "a"));
    let id = it.id.clone();
    let scan = e.register_scan(vec![it]);
    assert_eq!(e.clean_system_packages(&scan, &id), Err(CoreError::ScanExpired));
    assert!(calls.lock().unwrap().is_empty());
}
