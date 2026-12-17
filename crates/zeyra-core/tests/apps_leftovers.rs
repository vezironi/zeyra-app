//! Zeyra ile kaldırılan uygulamaların kalıntıları; geçici klasörlerle.
mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::app::App;
use zeyra_core::apps::leftovers::{candidates, LeftoverDirs};
use zeyra_core::apps::{AppEntry, AppKind, AppRecord, AppSource, Removed, Uninstall};
use zeyra_core::engine::CollisionChoice;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{Category, Safety};

fn removed(name: &str, publisher: &str, id: &str) -> Removed {
    Removed {
        name: name.into(),
        publisher: publisher.into(),
        id: id.into(),
        family: None,
        install_location: None,
        removed_at: 0,
    }
}

fn dirs(root: &Path) -> LeftoverDirs {
    let d = LeftoverDirs {
        roots: vec![root.join("Roaming"), root.join("Local")],
        packages: Some(root.join("Local/Packages")),
        flatpak: None,
        snap: None,
        home: root.to_owned(),
    };
    for r in &d.roots {
        fs::create_dir_all(r).unwrap();
    }
    d
}

fn mk(p: PathBuf) -> PathBuf {
    fs::create_dir_all(&p).unwrap();
    fs::write(p.join("ayar.json"), "{}").unwrap();
    p
}

#[test]
fn finds_name_and_publisher_folders() {
    let t = tempfile::tempdir().unwrap();
    let d = dirs(t.path());
    let a = mk(d.roots[0].join("Deneme Uygulaması"));
    let b = mk(d.roots[1].join("Zeyra Ltd").join("Deneme Uygulaması"));
    mk(d.roots[1].join("Zeyra Ltd").join("Başka"));
    let mut got = candidates(&removed("Deneme Uygulaması", "Zeyra Ltd", "hkcu:Deneme"), &d);
    got.sort();
    assert_eq!(
        got,
        [b, a].iter().cloned().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>()
    );
}

#[cfg(windows)]
#[test]
fn case_insensitive_on_windows() {
    let t = tempfile::tempdir().unwrap();
    let d = dirs(t.path());
    let a = mk(d.roots[0].join("DENEME"));
    assert_eq!(candidates(&removed("Deneme", "", "hkcu:x"), &d), [a]);
}

#[test]
fn skips_short_and_common_names() {
    let t = tempfile::tempdir().unwrap();
    let d = dirs(t.path());
    mk(d.roots[0].join("Go"));
    mk(d.roots[0].join("Microsoft"));
    mk(d.roots[1].join("Programs"));
    assert!(candidates(&removed("Go", "", "hkcu:Go"), &d).is_empty());
    assert!(candidates(&removed("Microsoft", "", "hkcu:Microsoft"), &d).is_empty());
    assert!(candidates(&removed("Programs", "Microsoft", "hkcu:p"), &d).is_empty());
}

#[test]
fn install_location_outside_home_skipped() {
    let t = tempfile::tempdir().unwrap();
    let d = dirs(&t.path().join("ev"));
    let outside = mk(t.path().join("disarida/Deneme"));
    let inside = mk(d.home.join("Programlar/Deneme Kur"));
    let mut r = removed("Hiçyok", "", "hkcu:x");
    r.install_location = Some(outside);
    assert!(candidates(&r, &d).is_empty());
    r.install_location = Some(inside.clone());
    assert_eq!(candidates(&r, &d), [inside]);
}

#[test]
fn store_packages_folder() {
    let t = tempfile::tempdir().unwrap();
    let d = dirs(t.path());
    let p = mk(d.packages.clone().unwrap().join("Zeyra.Deneme_abc123"));
    let mut r = removed("Deneme", "Zeyra", "store:Zeyra.Deneme_abc123");
    r.family = Some("Zeyra.Deneme_abc123".into());
    assert_eq!(candidates(&r, &d), [p]);
}

struct Installed(Vec<AppRecord>);
impl AppSource for Installed {
    fn list(&self) -> Option<Vec<AppRecord>> {
        Some(self.0.clone())
    }
}

fn installed(id: &str, name: &str, family: Option<&str>) -> AppRecord {
    AppRecord {
        entry: AppEntry {
            id: id.into(),
            name: name.into(),
            publisher: String::new(),
            bytes: None,
            installed: None,
            kind: AppKind::Desktop,
        },
        uninstall: Uninstall::Command(r"C:\x.exe".into()),
        install_location: None,
        family: family.map(Into::into),
        icon: None,
    }
}

fn app_with(w: &World, removed_apps: &[Removed]) -> App {
    app_installed(w, removed_apps, vec![])
}

fn app_installed(w: &World, removed_apps: &[Removed], apps: Vec<AppRecord>) -> App {
    let base = w.policy();
    let policy = move |excluded| zeyra_core::safety::SafetyPolicy { excluded, ..base.clone() };
    let data = w.root.join("veri");
    fs::create_dir_all(&data).unwrap();
    fs::write(data.join("removed-apps.json"), serde_json::to_vec(removed_apps).unwrap()).unwrap();
    let d = LeftoverDirs {
        roots: vec![w.appdata.clone()],
        packages: None,
        flatpak: None,
        snap: None,
        home: w.home.clone(),
    };
    App::open(&data, Box::new(FakeTrash::new(&w.root)), Box::new(policy))
        .unwrap()
        .with_leftover_dirs(d)
        .with_apps(vec![Box::new(Installed(apps))])
}

#[test]
fn leftovers_are_review_and_undoable() {
    let w = world();
    let left = mk(w.appdata.join("Deneme Uygulaması"));
    let a = app_with(&w, &[removed("Deneme Uygulaması", "", "hkcu:d")]);
    let l = a.leftovers();
    assert_eq!(l.items.len(), 1);
    let it = &l.items[0];
    assert_eq!((it.category, it.safety), (Category::Leftover, Safety::Review));
    assert_eq!(it.label, "Deneme Uygulaması");
    let rep = a.clean(&l.scan_id, std::slice::from_ref(&it.id), &mut |_, _| {}).unwrap();
    assert!(!left.exists());
    a.restore(rep.op, CollisionChoice::Skip).unwrap();
    assert!(left.join("ayar.json").exists());
}

#[test]
fn care_counts_leftovers() {
    let w = world();
    mk(w.appdata.join("Deneme Uygulaması"));
    let a = app_with(&w, &[removed("Deneme Uygulaması", "", "hkcu:d")]);
    assert_eq!(a.care_summary().leftovers, None, "aranmadan bilinmez");
    a.leftovers();
    let s = a.care_summary();
    assert_eq!(s.leftovers.map(|l| l.count), Some(1));
    let left = w.appdata.join("Deneme Uygulaması/ayar.json");
    assert_eq!(s.freeable_bytes, on_disk(&left), "kalıntı toplama girer");
}

#[test]
fn folder_of_a_still_installed_app_is_not_proposed() {
    let w = world();
    mk(w.appdata.join("Ortak"));
    // Aynı adlı başka bir kurulum (ör. hem 32 hem 64 bit kaydı) hâlâ duruyor.
    let a = app_installed(&w, &[removed("Ortak", "", "hklm32:o")], vec![installed("hklm:o", "Ortak", None)]);
    assert!(a.leftovers().items.is_empty());
}

#[test]
fn reinstalled_app_is_forgotten() {
    let w = world();
    mk(w.appdata.join("Discord"));
    let a = app_installed(
        &w,
        &[removed("Discord", "", "hkcu:Discord")],
        vec![installed("hkcu:Discord", "Discord", None)],
    );
    assert!(a.leftovers().items.is_empty());
    assert!(a.removed_apps().is_empty(), "yeniden kurulan uygulama hatırlanmaz");
}

#[test]
fn same_family_installed_elsewhere_is_not_proposed() {
    let w = world();
    let d = w.home.join(".var/app/org.x.Y");
    mk(d.clone());
    let mut r = removed("Y Uygulaması", "", "flatpak:user:org.x.Y");
    r.family = Some("org.x.Y".into());
    let mut a =
        app_installed(&w, &[r], vec![installed("flatpak:system:org.x.Y", "Y Uygulaması", Some("org.x.Y"))]);
    a = a.with_leftover_dirs(LeftoverDirs {
        roots: vec![],
        packages: None,
        flatpak: Some(w.home.join(".var/app")),
        snap: None,
        home: w.home.clone(),
    });
    assert!(a.leftovers().items.is_empty());
}

#[test]
fn cleanup_item_inside_leftover_counted_once() {
    let w = world();
    let left = mk(w.appdata.join("Discord"));
    fs::create_dir_all(left.join("Cache")).unwrap();
    fs::write(left.join("Cache/c"), "0123456789").unwrap();
    let a = app_with(&w, &[removed("Discord", "", "hkcu:d")]);
    a.finish_scan(&a.begin_scan(), vec![item(&left.join("Cache"))]).unwrap();
    a.leftovers();
    let s = a.care_summary();
    let (cache, own) = (on_disk(&left.join("Cache/c")), on_disk(&left.join("ayar.json")));
    assert_eq!(s.review.bytes, cache);
    assert_eq!(s.leftovers.map(|l| l.bytes), Some(cache + own));
    assert_eq!(s.freeable_bytes, cache + own, "Cache hem Temizlik'te hem kalıntının içinde; bir kez sayılır");
}

#[test]
fn install_location_in_personal_folders_skipped() {
    // Belgeler/Masaüstü/İndirilenler içindeki "kurulum klasöründe" kullanıcının kendi dosyaları olabilir.
    let t = tempfile::tempdir().unwrap();
    let d = dirs(&t.path().join("ev"));
    let mut r = removed("Hiçyok", "", "hkcu:x");
    for f in ["Documents/Oyun", "Desktop/Araç", "Downloads/Kur"] {
        r.install_location = Some(mk(d.home.join(f)));
        assert!(candidates(&r, &d).is_empty(), "{f}");
    }
}
