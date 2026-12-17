//! Microsoft Store uygulamaları; yalnızca okur.
#![cfg(windows)]
use zeyra_core::apps::store::{visible, StoreApps};
use zeyra_core::apps::{AppKind, AppSource, Uninstall};

#[test]
fn visibility_rules() {
    assert!(visible(false, false, false));
    assert!(!visible(true, false, false), "çatı paketi");
    assert!(!visible(false, true, false), "kaynak paketi");
    assert!(!visible(false, false, true), "sistem imzalı");
}

/// Windows'la gelen Haberler, To Do gibi uygulamalar "stub" işaretlidir ama gerçek uygulamadır.
#[test]
fn bundled_windows_apps_are_listed_when_present() {
    let list = StoreApps.list().unwrap();
    let installed = |fam: &str| {
        let m = windows::Management::Deployment::PackageManager::new().unwrap();
        m.FindPackagesByUserSecurityId(&windows::core::HSTRING::new())
            .unwrap()
            .into_iter()
            .any(|p| p.Id().unwrap().FamilyName().unwrap() == fam)
    };
    for fam in ["Microsoft.BingNews_8wekyb3d8bbwe", "Microsoft.Todos_8wekyb3d8bbwe"] {
        if installed(fam) {
            assert!(list.iter().any(|r| r.entry.id == format!("store:{fam}")), "{fam} listelenmeli");
        }
    }
}

#[test]
fn real_store_list_reads() {
    let list = StoreApps.list().unwrap();
    for r in &list {
        assert!(r.entry.id.starts_with("store:"), "{}", r.entry.id);
        assert_eq!(r.entry.kind, AppKind::Store);
        assert!(matches!(&r.uninstall, Uninstall::Store(n) if !n.is_empty()));
        assert!(!r.entry.name.is_empty());
    }
    let mut ids: Vec<_> = list.iter().map(|r| &r.entry.id).collect();
    let n = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), n, "aile başına bir satır");
}
