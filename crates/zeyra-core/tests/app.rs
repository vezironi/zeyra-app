mod common;
use common::*;
use zeyra_core::app::App;
use zeyra_core::engine::CollisionChoice;
use zeyra_core::history::RecordState;
use zeyra_core::settings::Settings;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{CoreError, Outcome, Reason};

fn app(w: &World) -> App {
    let base = w.policy();
    let policy = move |excluded| zeyra_core::safety::SafetyPolicy { excluded, ..base.clone() };
    App::open(&w.root.join("veri"), Box::new(FakeTrash::new(&w.root)), Box::new(policy)).unwrap()
}

#[test]
fn second_scan_cancels_first() {
    let w = world();
    let a = app(&w);
    let first = a.begin_scan();
    let second = a.begin_scan();
    assert!(first.cancel.is_cancelled() && !second.cancel.is_cancelled());
    assert_eq!(a.finish_scan(&first, vec![]), None);
    assert!(a.finish_scan(&second, vec![]).is_some());
}

#[test]
fn clean_during_scan_is_rejected() {
    let w = world();
    let a = app(&w);
    let f = w.file("a", "a");
    let it = item(&f);
    let scan = a.finish_scan(&a.begin_scan(), vec![it.clone()]).unwrap();
    let running = a.begin_scan();
    assert_eq!(
        a.clean(&scan, std::slice::from_ref(&it.id), &mut |_, _| {}).unwrap_err(),
        CoreError::ScanExpired
    );
    assert!(f.exists());
    a.cancel_scan();
    assert!(running.cancel.is_cancelled());
}

#[test]
fn settings_change_updates_policy_and_survives_restart() {
    let w = world();
    let a = app(&w);
    let f = w.file("gizli/a", "a");
    let it = item(&f);
    let scan = a.finish_scan(&a.begin_scan(), vec![it.clone()]).unwrap();
    let s = Settings { excluded: vec![w.home.join("gizli")], ..Default::default() };
    a.save_settings(s.clone()).unwrap();
    let rep = a.clean(&scan, std::slice::from_ref(&it.id), &mut |_, _| {}).unwrap();
    assert_eq!(rep.results[0].outcome, Outcome::Skipped(Reason::Protected));
    drop(a);
    let a = app(&w);
    assert_eq!(a.startup().settings, s);
    assert!(!a.startup().settings_were_reset);
    let scan = a.finish_scan(&a.begin_scan(), vec![it.clone()]).unwrap();
    a.clean(&scan, &[it.id], &mut |_, _| {}).unwrap();
    assert!(f.exists());
}

#[test]
fn corrupt_settings_are_reported() {
    let w = world();
    std::fs::create_dir_all(w.root.join("veri")).unwrap();
    std::fs::write(w.root.join("veri/settings.json"), "{").unwrap();
    assert!(app(&w).startup().settings_were_reset);
}

#[test]
fn history_view_shows_result() {
    let w = world();
    let a = app(&w);
    let it = item(&w.file("a", "a"));
    let scan = a.finish_scan(&a.begin_scan(), vec![it.clone()]).unwrap();
    assert_eq!(a.item_path(&scan, &it.id), Some(it.path.clone()));
    let op = a.clean(&scan, &[it.id], &mut |_, _| {}).unwrap().op;
    let h = a.list_history().unwrap();
    assert_eq!((h[0].id, h[0].records[0].state), (op, RecordState::Trashed));
    a.restore(op, CollisionChoice::Skip).unwrap();
    assert_eq!(a.list_history().unwrap()[0].records[0].state, RecordState::Restored);
}

#[test]
fn unreadable_settings_are_never_overwritten() {
    let w = world();
    let dir = w.root.join("veri");
    // Okunamayan ama var olan ayar: aynı adlı klasör her sistemde okuma hatası verir.
    std::fs::create_dir_all(dir.join("settings.json")).unwrap();
    std::fs::write(dir.join("settings.json/icerik"), "önemli").unwrap();
    std::fs::write(dir.join("settings.json.bak"), "daha eski yedek").unwrap();
    let a = app(&w);
    assert!(a.startup().settings_were_reset);
    a.save_settings(Settings { onboarded: true, ..Default::default() }).unwrap();
    assert_eq!(std::fs::read_to_string(dir.join("settings.json.bak")).unwrap(), "daha eski yedek");
    assert_eq!(std::fs::read_to_string(dir.join("settings.json.1.bak/icerik")).unwrap(), "önemli");
    assert!(app(&w).startup().settings.onboarded);
}

#[test]
fn corrupt_history_is_set_aside_and_reported() {
    let w = world();
    let dir = w.root.join("veri");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("history.db"), "bu bir veritabanı değil".repeat(100)).unwrap();
    let a = app(&w);
    assert!(a.startup().history_was_reset);
    assert!(a.list_history().unwrap().is_empty());
    assert!(dir.join("history.db.bak").exists());
    drop(a);
    assert!(!app(&w).startup().history_was_reset);
}

#[test]
fn all_disks_are_listed_home_first() {
    let disks = zeyra_core::app::disks();
    let home = dunce::canonicalize(dirs::home_dir().unwrap()).unwrap();
    assert!(home.starts_with(&disks[0].mount), "{disks:?}");
    assert!(disks.iter().all(|d| d.total_bytes > 0 && d.free_bytes <= d.total_bytes), "{disks:?}");
    let mut mounts: Vec<_> = disks.iter().map(|d| &d.mount).collect();
    mounts.sort();
    mounts.dedup();
    assert_eq!(mounts.len(), disks.len());
}

#[test]
fn disk_usage_is_remembered_and_refreshed_only_when_old() {
    use zeyra_core::app::DiskView;
    let w = world();
    w.file("foto/a.jpg", &"x".repeat(8192));
    let disk = DiskView {
        mount: w.root.display().to_string(),
        label: String::new(),
        total_bytes: 1 << 30,
        free_bytes: 1 << 29,
    };
    let seen = std::sync::Mutex::new(vec![]);
    let a = app(&w);
    assert!(a.cached_usage().is_empty());
    a.measure_disks(std::slice::from_ref(&disk), false, &|u| seen.lock().unwrap().push(u));
    let last = seen.lock().unwrap().pop().unwrap();
    assert!(last.finished);
    assert_eq!(last.parts.iter().map(|p| p.bytes).sum::<u64>(), 1 << 29);
    drop(a);
    let a = app(&w);
    assert_eq!(a.cached_usage(), [last]);
    seen.lock().unwrap().clear();
    a.measure_disks(std::slice::from_ref(&disk), false, &|u| seen.lock().unwrap().push(u));
    assert!(seen.lock().unwrap().is_empty(), "yeni ölçüm varken tekrar ölçülmemeli");
    a.measure_disks(&[disk], true, &|u| seen.lock().unwrap().push(u));
    assert!(seen.lock().unwrap().last().unwrap().finished);
}
