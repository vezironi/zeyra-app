//! Microsoft Store uygulamaları; yalnızca okur.
#![cfg(windows)]
use zeyra_core::apps::store::{visible, StoreApps};
use zeyra_core::apps::{AppKind, AppSource, Uninstall};

#[test]
fn visibility_rules() {
    assert!(visible(false, false, false, false));
    assert!(!visible(true, false, false, false), "çatı paketi");
    assert!(!visible(false, true, false, false), "kaynak paketi");
    assert!(!visible(false, false, true, false), "sistem imzalı");
    assert!(!visible(false, false, false, true), "yer tutucu (stub)");
}

#[test]
fn real_store_list_reads() {
    let list = StoreApps.list();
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
