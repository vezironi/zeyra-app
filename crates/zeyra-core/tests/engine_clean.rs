mod common;
use common::*;
use std::fs;
use zeyra_core::engine::Engine;
use zeyra_core::history::{History, RecordState};
use zeyra_core::trash::{FakeTrash, TrashBackend, VolumeQuota};
use zeyra_core::{CoreError, Outcome, Reason, ScanItem};

struct Rig {
    w: World,
    trash: FakeTrash,
    engine: Engine,
}

fn rig() -> Rig {
    let w = world();
    let trash = FakeTrash::new(&w.root);
    let history = History::open(&w.root.join("h.db")).unwrap();
    let engine = Engine::new(w.policy(), Box::new(trash.clone()), history);
    Rig { w, trash, engine }
}

impl Rig {
    fn clean(&mut self, items: Vec<ScanItem>) -> Vec<Outcome> {
        let ids: Vec<_> = items.iter().map(|i| i.id.clone()).collect();
        let scan = self.engine.register_scan(items);
        let report = self.engine.clean(&scan, &ids, &mut |_, _| {}).unwrap();
        report.results.into_iter().map(|r| r.outcome).collect()
    }
}

#[test]
fn moves_selected_only() {
    let mut r = rig();
    let (a, b) = (r.w.file("a", "aaa"), r.w.file("b", "b"));
    let items = vec![item(&a), item(&b)];
    let id = items[0].id.clone();
    let scan = r.engine.register_scan(items);
    let mut seen = vec![];
    let rep = r.engine.clean(&scan, &[id.clone(), id], &mut |d, t| seen.push((d, t))).unwrap();
    assert!(!a.exists() && b.exists());
    assert_eq!(rep.results.len(), 1);
    assert!(rep.trashed_bytes >= 3);
    assert_eq!(seen.last(), Some(&(1, 1)));
    let op = r.engine.history().get(rep.op).unwrap().unwrap();
    assert_eq!(op.records[0].state, RecordState::Trashed);
    assert_eq!(op.records[0].trash, Some(r.trash.list().unwrap()[0].clone()));
    assert!(op.finished_at.is_some());
}

#[test]
fn unknown_id_is_reported() {
    let mut r = rig();
    let scan = r.engine.register_scan(vec![]);
    let rep = r.engine.clean(&scan, &["yok".into()], &mut |_, _| {}).unwrap();
    assert_eq!(rep.results[0].outcome, Outcome::Skipped(Reason::UnknownItem));
}

#[test]
fn second_call_is_rejected() {
    let mut r = rig();
    let a = r.w.file("a", "a");
    let it = item(&a);
    let scan = r.engine.register_scan(vec![it.clone()]);
    r.engine.clean(&scan, std::slice::from_ref(&it.id), &mut |_, _| {}).unwrap();
    r.w.file("a", "a");
    assert_eq!(r.engine.clean(&scan, &[it.id], &mut |_, _| {}).unwrap_err(), CoreError::ScanExpired);
    assert!(a.exists());
    assert_eq!(r.trash.list().unwrap().len(), 1);
}

#[test]
fn newer_scan_replaces_older() {
    let mut r = rig();
    let a = r.w.file("a", "a");
    let it = item(&a);
    let old = r.engine.register_scan(vec![it.clone()]);
    r.engine.register_scan(vec![it.clone()]);
    assert_eq!(r.engine.clean(&old, &[it.id], &mut |_, _| {}).unwrap_err(), CoreError::ScanExpired);
    assert!(a.exists());
}

#[test]
fn changed_item_is_skipped() {
    let mut r = rig();
    let a = r.w.file("a", "a");
    let it = item(&a);
    r.w.file("a", "kullanıcının yeni işi");
    assert_eq!(r.clean(vec![it]), [Outcome::Skipped(Reason::Changed)]);
    assert!(a.exists());
}

#[test]
fn protected_item_is_skipped() {
    let mut r = rig();
    let p = r.w.system.join("x.dll");
    assert_eq!(r.clean(vec![item(&p)]), [Outcome::Skipped(Reason::Protected)]);
    assert!(p.exists());
}

#[test]
fn quota_blocks_before_any_move() {
    let mut r = rig();
    let (a, b) = (r.w.file("a", "123456"), r.w.file("b", "123456"));
    r.trash.set_quota(VolumeQuota { key: "k".into(), volume: "C:".into(), free: 10, enabled: true });
    let items = vec![item(&a), item(&b)];
    let ids: Vec<_> = items.iter().map(|i| i.id.clone()).collect();
    let scan = r.engine.register_scan(items);
    let err = r.engine.clean(&scan, &ids, &mut |_, _| {}).unwrap_err();
    assert_eq!(err, CoreError::QuotaExceeded { volume: "C:".into(), needed: 12, free: 10 });
    assert!(a.exists() && b.exists());
    assert!(r.engine.history().list(9).unwrap().is_empty());
    // Seçim azaltılınca aynı tarama kullanılabilir.
    r.engine.clean(&scan, &ids[..1], &mut |_, _| {}).unwrap();
    assert!(!a.exists() && b.exists());
}

#[test]
fn disabled_trash_never_deletes() {
    let mut r = rig();
    let a = r.w.file("a", "a");
    r.trash.set_quota(VolumeQuota { key: "k".into(), volume: "N:".into(), free: 0, enabled: false });
    assert_eq!(r.clean(vec![item(&a)]), [Outcome::Skipped(Reason::TrashUnavailable)]);
    assert!(a.exists());
}

#[test]
fn one_failure_does_not_stop() {
    let mut r = rig();
    let (a, b) = (r.w.file("a", "a"), r.w.file("b", "b"));
    r.trash.fail(&a, Reason::InUse);
    assert_eq!(r.clean(vec![item(&a), item(&b)]), [Outcome::Failed(Reason::InUse), Outcome::Trashed]);
    assert!(a.exists() && !b.exists());
}

#[test]
fn history_opened_before_move() {
    let mut r = rig();
    let a = r.w.file("a", "a");
    let db = r.w.root.join("h.db");
    let (tx, rx) = std::sync::mpsc::channel();
    r.trash.before_put(move |p| {
        let pending = History::open(&db).unwrap().pending().unwrap();
        tx.send(pending.iter().any(|(_, _, rec)| rec.path == p)).unwrap();
    });
    r.clean(vec![item(&a)]);
    assert!(rx.try_recv().unwrap());
}

#[test]
fn irreversible_or_blocked_item_is_rejected() {
    let mut r = rig();
    let (a, b) = (r.w.file("a", "a"), r.w.file("b", "b"));
    let one = ScanItem { reversible: false, ..item(&a) };
    let two = ScanItem { blocked_by: Some("Chrome".into()), ..item(&b) };
    assert_eq!(r.clean(vec![one, two]), vec![Outcome::Skipped(Reason::Blocked); 2]);
    assert!(a.exists() && b.exists());
    assert_eq!(fs::read_to_string(a).unwrap(), "a");
}

fn copies(r: &Rig) -> Vec<ScanItem> {
    ["1", "2", "3"].map(|n| ScanItem { group: Some(9), ..item(&r.w.file(&format!("k{n}"), "aynı")) }).into()
}

#[test]
fn last_copy_always_stays() {
    let mut r = rig();
    let items = copies(&r);
    let out = r.clean(items);
    assert_eq!(out, [Outcome::Trashed, Outcome::Trashed, Outcome::Skipped(Reason::LastCopy)]);
    assert!(r.w.home.join("k3").exists());
}

#[test]
fn copy_is_kept_when_the_other_one_vanished_or_changed() {
    for change in [None, Some("başka içerik")] {
        let mut r = rig();
        let items: Vec<_> = copies(&r).into_iter().take(2).collect();
        let scan = r.engine.register_scan(items.clone());
        match change {
            None => fs::remove_file(&items[1].path).unwrap(),
            Some(text) => fs::write(&items[1].path, text).unwrap(),
        }
        let rep = r.engine.clean(&scan, std::slice::from_ref(&items[0].id), &mut |_, _| {}).unwrap();
        assert_eq!(rep.results[0].outcome, Outcome::Skipped(Reason::LastCopy));
        assert!(items[0].path.exists());
    }
}

#[test]
fn scans_of_different_tools_live_side_by_side() {
    use zeyra_core::engine::ScanSlot;
    let mut r = rig();
    let (a, b) = (r.w.file("a", "a"), r.w.file("b", "b"));
    let cleanup = r.engine.register_scan(vec![item(&a)]);
    let old = r.engine.register_scan_in(ScanSlot::Large, vec![item(&b)]);
    let large = r.engine.register_scan_in(ScanSlot::Large, vec![item(&b)]);
    assert_eq!(r.engine.clean(&old, &[], &mut |_, _| {}).unwrap_err(), CoreError::ScanExpired);
    r.engine.clean(&large, &[item(&b).id], &mut |_, _| {}).unwrap();
    r.engine.clean(&cleanup, &[item(&a).id], &mut |_, _| {}).unwrap();
    assert!(!a.exists() && !b.exists());
}

#[test]
fn the_same_file_under_another_path_does_not_count_as_a_copy() {
    let mut r = rig();
    let real = r.w.file("gercek/a", "aynı");
    link_dir(real.parent().unwrap(), &r.w.home.join("baska"));
    let items = vec![
        ScanItem { group: Some(1), ..item(&real) },
        ScanItem { group: Some(1), ..item(&r.w.home.join("baska/a")) },
    ];
    let scan = r.engine.register_scan(items.clone());
    let rep = r.engine.clean(&scan, &[items[0].id.clone()], &mut |_, _| {}).unwrap();
    assert_eq!(rep.results[0].outcome, Outcome::Skipped(Reason::LastCopy));
    assert!(real.exists());
}

#[test]
fn installed_program_folder_is_protected_for_browsing() {
    use zeyra_core::safety::Tool;
    let r = rig();
    let f = r.w.file("Programlar/X/x.bin", "x");
    let mut p = r.w.policy();
    p.programs = vec![f.parent().unwrap().to_path_buf()];
    assert_eq!(p.check(&f, Tool::Browse), Err(Reason::Protected));
    assert_eq!(p.check(&r.w.home.join("Programlar"), Tool::Browse), Err(Reason::Protected));
    assert_eq!(p.check(&f, Tool::Cleanup), Ok(()));
}

#[test]
fn file_opened_after_scan_is_not_moved() {
    // Linux açık dosyayı da taşır; taramadan sonra açılan geçici dosya taşınmadan hemen önce yeniden sorulur.
    let mut r = rig();
    let a = r.w.file("a", "aaa");
    let open = a.clone();
    r.engine = std::mem::replace(
        &mut r.engine,
        Engine::new(r.w.policy(), Box::new(r.trash.clone()), History::open(&r.w.root.join("h2.db")).unwrap()),
    )
    .with_open_probe(Box::new(move || vec![open.clone()]));
    assert_eq!(r.clean(vec![item(&a)]), vec![Outcome::Skipped(Reason::InUse)]);
    assert!(a.exists());
}

#[cfg(unix)]
#[test]
fn open_file_through_a_symlinked_folder_is_caught() {
    let mut r = rig();
    let real = r.w.home.join("gercek");
    std::fs::create_dir_all(&real).unwrap();
    let f = real.join("a");
    std::fs::write(&f, "x").unwrap();
    let link = r.w.home.join("baglanti");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    // /proc gerçek yolu verir; öğe bağlantı üzerinden bulunmuş olabilir.
    let open = std::fs::canonicalize(&f).unwrap();
    r.engine = std::mem::replace(
        &mut r.engine,
        Engine::new(r.w.policy(), Box::new(r.trash.clone()), History::open(&r.w.root.join("h3.db")).unwrap()),
    )
    .with_open_probe(Box::new(move || vec![open.clone()]));
    assert_eq!(r.clean(vec![item(&link.join("a"))]), vec![Outcome::Skipped(Reason::InUse)]);
}
