//! Gerçek sistem çöpüyle çalışır; yalnızca kendi koyduğu öğelere dokunur.
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::trash::{RestoreError, SystemTrash, TrashBackend, TrashEntry};

/// Çöpe gidebilmesi için ev klasörüyle aynı diskte, benzersiz adlı klasör.
fn dir() -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::Builder::new().prefix("zeyra-test-").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let p = dunce::canonicalize(d.path()).unwrap();
    (d, p)
}

fn entry(t: &SystemTrash, p: &Path) -> Option<TrashEntry> {
    t.list().unwrap().into_iter().find(|e| e.original_path == p)
}

#[test]
fn put_restore_roundtrip() {
    let t = SystemTrash::new();
    let (_d, d) = dir();
    for name in ["Çöp ğüşı İ.txt", "a b.tar.gz", "uzantısız"] {
        let f = d.join(name);
        fs::write(&f, name).unwrap();
        t.put(&f).unwrap();
        assert!(!f.exists());
        let e = entry(&t, &f).unwrap_or_else(|| panic!("{name} çöpte yok"));
        t.restore(&e).unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), name);
        assert!(matches!(t.restore(&e), Err(RestoreError::Gone)));
    }
}

#[test]
fn restores_directory_into_deleted_parent() {
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let sub = d.join("ust/alt");
    fs::create_dir_all(&sub).unwrap();
    fs::write(sub.join("f"), "f").unwrap();
    t.put(&sub).unwrap();
    fs::remove_dir(d.join("ust")).unwrap();
    t.restore(&entry(&t, &sub).unwrap()).unwrap();
    assert_eq!(fs::read_to_string(sub.join("f")).unwrap(), "f");
}

#[test]
fn restore_never_overwrites() {
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let f = d.join("a.txt");
    fs::write(&f, "eski").unwrap();
    t.put(&f).unwrap();
    fs::write(&f, "yeni").unwrap();
    let e = entry(&t, &f).unwrap();
    assert!(matches!(t.restore(&e), Err(RestoreError::Collision(p)) if p == f));
    assert_eq!(fs::read_to_string(&f).unwrap(), "yeni");
    let copy = d.join("a (geri alınan).txt");
    t.restore_as(&e, &copy).unwrap();
    assert_eq!(fs::read_to_string(&copy).unwrap(), "eski");
    assert_eq!(fs::read_to_string(&f).unwrap(), "yeni");
}

#[test]
fn purge_removes_only_own() {
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let (a, b) = (d.join("a"), d.join("b"));
    for p in [&a, &b] {
        fs::write(p, "x").unwrap();
        t.put(p).unwrap();
    }
    t.purge(&entry(&t, &a).unwrap()).unwrap();
    assert!(entry(&t, &a).is_none());
    let other = entry(&t, &b).expect("diğer öğe kalmalı");
    t.purge(&other).unwrap();
}

#[cfg(windows)]
#[test]
fn directory_with_open_file_stays_whole() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let sub = d.join("k");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("acik"), "1").unwrap();
    fs::write(sub.join("diger"), "2").unwrap();
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(sub.join("acik")).unwrap();
    assert_eq!(t.put(&sub), Err(zeyra_core::Reason::InUse));
    assert!(sub.join("acik").exists() && sub.join("diger").exists());
    drop(held);
}

#[cfg(windows)]
#[test]
fn quota_is_known_for_local_disk() {
    let (_d, d) = dir();
    let q = SystemTrash::new().quota(&d).unwrap();
    assert!(q.volume.to_lowercase().starts_with(&d.to_string_lossy()[..2].to_lowercase()), "{q:?}");
}

mod common;

#[test]
fn engine_cleans_and_restores_with_real_trash() {
    use zeyra_core::engine::{CollisionChoice, Engine, RestoreOutcome};
    use zeyra_core::safety::SafetyPolicy;
    let (_d, d) = dir();
    let f = d.join("node_modules/paket/a.js");
    fs::create_dir_all(f.parent().unwrap()).unwrap();
    fs::write(&f, "a").unwrap();
    let history = zeyra_core::history::History::open(&d.join("h.db")).unwrap();
    let policy = SafetyPolicy {
        system: vec![],
        home: d.clone(),
        app_data: vec![],
        user_roots: vec![],
        programs: vec![],
        excluded: vec![],
    };
    let mut e = Engine::new(policy, Box::new(SystemTrash::new()), history);
    let it = common::item(&d.join("node_modules"));
    let scan = e.register_scan(vec![it.clone()]);
    let rep = e.clean(&scan, &[it.id], &mut |_, _| {}).unwrap();
    assert!(!d.join("node_modules").exists(), "{rep:?}");
    assert_eq!(e.restore(rep.op, CollisionChoice::Skip).unwrap()[0].outcome, RestoreOutcome::Restored);
    assert_eq!(fs::read_to_string(&f).unwrap(), "a");
}

#[test]
fn identity_must_match_fully() {
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let f = d.join("a");
    fs::write(&f, "a").unwrap();
    t.put(&f).unwrap();
    let e = entry(&t, &f).unwrap();
    let other = TrashEntry { original_path: d.join("b"), ..e.clone() };
    let older = TrashEntry { deleted_at: e.deleted_at - 7, ..e.clone() };
    for wrong in [other, older] {
        assert_eq!(t.purge(&wrong), Err(zeyra_core::Reason::Missing));
        assert_eq!(t.restore(&wrong), Err(RestoreError::Gone));
    }
    t.restore(&e).unwrap();
}

#[cfg(windows)]
#[test]
fn final_rename_refuses_to_replace() {
    let (_d, d) = dir();
    let (a, b) = (d.join("a"), d.join("b"));
    fs::write(&a, "eski").unwrap();
    fs::write(&b, "yeni").unwrap();
    assert_eq!(
        zeyra_core::platform::rename_new(&a, &b).unwrap_err().kind(),
        std::io::ErrorKind::AlreadyExists
    );
    assert_eq!(fs::read_to_string(&b).unwrap(), "yeni");
    assert!(a.exists());
}

#[cfg(windows)]
#[test]
fn name_with_leading_space_is_refused() {
    // Windows bu adı çöpte kırpar; geri alma yanlış adla döndürürdü.
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let f = d.join(" bosluk.txt");
    fs::write(&f, "a").unwrap();
    assert_eq!(t.put(&f), Err(zeyra_core::Reason::TrashUnavailable));
    assert!(f.exists());
}

#[cfg(windows)]
#[test]
fn half_finished_restore_is_completed_later() {
    use std::os::windows::fs::OpenOptionsExt;
    use zeyra_core::trash::staging_path;
    let t = SystemTrash::new();
    let (_d, d) = dir();
    let sub = d.join("k");
    fs::create_dir(&sub).unwrap();
    fs::write(sub.join("f"), "f").unwrap();
    t.put(&sub).unwrap();
    let e = entry(&t, &sub).unwrap();
    t.restore(&e).unwrap();
    // Uygulama, çöpten çıkarma ile ad verme arasında kapanmış gibi.
    let staging = staging_path(&e, &d);
    fs::rename(&sub, &staging).unwrap();
    let held = fs::OpenOptions::new().read(true).share_mode(1).open(staging.join("f")).unwrap();
    assert_eq!(t.restore(&e), Err(RestoreError::Stranded(staging.clone())));
    drop(held);
    t.restore(&e).unwrap();
    assert_eq!(fs::read_to_string(sub.join("f")).unwrap(), "f");
    assert!(!staging.exists());
}

/// Akıllı Bakım uçtan uca: yalnızca Güvenli öğe gerçek çöpe gider ve geri alınınca döner.
#[test]
fn smart_care_moves_safe_and_undoes() {
    use zeyra_core::app::App;
    use zeyra_core::engine::CollisionChoice;
    use zeyra_core::safety::SafetyPolicy;
    use zeyra_core::Safety;
    let (_d, d) = dir();
    let home = d.join("home");
    let policy = SafetyPolicy {
        system: vec![],
        home: home.clone(),
        app_data: vec![],
        user_roots: vec![],
        programs: vec![],
        excluded: vec![],
    };
    let a =
        App::open(&d.join("veri"), Box::new(SystemTrash::new()), Box::new(move |_| policy.clone())).unwrap();
    let write = |rel: &str| {
        let p = home.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, rel).unwrap();
        p
    };
    let safe = write("önbellek/a.bin");
    let review = write("geçici/b.tmp");
    let items =
        vec![zeyra_core::ScanItem { safety: Safety::Safe, ..common::item(&safe) }, common::item(&review)];
    let scan = a.finish_scan(&a.begin_scan(), items).unwrap();
    let rep = a.clean_safe(&scan, &mut |_, _| {}).unwrap();
    assert!(!safe.exists() && review.exists());
    a.restore(rep.op, CollisionChoice::Skip).unwrap();
    assert_eq!(fs::read_to_string(&safe).unwrap(), "önbellek/a.bin");
}
