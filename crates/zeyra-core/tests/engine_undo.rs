mod common;
use common::*;
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use zeyra_core::engine::{CollisionChoice, Engine, RestoreOutcome};
use zeyra_core::history::{History, RecordState};
use zeyra_core::trash::{FakeTrash, TrashBackend};
use zeyra_core::OpId;

fn engine(w: &World, t: &FakeTrash) -> Engine {
    Engine::new(w.policy(), Box::new(t.clone()), History::open(&w.root.join("h.db")).unwrap())
}

fn clean(e: &mut Engine, paths: &[&Path]) -> OpId {
    let items: Vec<_> = paths.iter().map(|p| item(p)).collect();
    let ids: Vec<_> = items.iter().map(|i| i.id.clone()).collect();
    let scan = e.register_scan(items);
    e.clean(&scan, &ids, &mut |_, _| {}).unwrap().op
}

fn outcomes(e: &mut Engine, op: OpId, c: CollisionChoice) -> Vec<RestoreOutcome> {
    e.restore(op, c).unwrap().into_iter().map(|r| r.outcome).collect()
}

fn setup() -> (World, FakeTrash, Engine) {
    let w = world();
    let t = FakeTrash::new(&w.root);
    let e = engine(&w, &t);
    (w, t, e)
}

#[test]
fn restores_to_original_path() {
    let (w, t, mut e) = setup();
    let a = w.file("d/a", "içerik");
    let op = clean(&mut e, &[a.parent().unwrap()]);
    assert_eq!(outcomes(&mut e, op, CollisionChoice::Skip), [RestoreOutcome::Restored]);
    assert_eq!(fs::read_to_string(&a).unwrap(), "içerik");
    assert!(t.list().unwrap().is_empty());
    assert!(e.restore(op, CollisionChoice::Skip).unwrap().is_empty());
}

#[test]
fn collision_is_asked_then_restored_as_copy() {
    let (w, _t, mut e) = setup();
    let a = w.file("a.txt", "eski");
    let op = clean(&mut e, &[&a]);
    w.file("a.txt", "yeni");
    w.file("a (geri alınan).txt", "başka");
    assert_eq!(outcomes(&mut e, op, CollisionChoice::Skip), [RestoreOutcome::Collision]);
    assert_eq!(fs::read_to_string(&a).unwrap(), "yeni");
    assert_eq!(outcomes(&mut e, op, CollisionChoice::RestoreAsCopy), [RestoreOutcome::Restored]);
    assert_eq!(fs::read_to_string(&a).unwrap(), "yeni");
    assert_eq!(fs::read_to_string(w.home.join("a (geri alınan).txt")).unwrap(), "başka");
    assert_eq!(fs::read_to_string(w.home.join("a (geri alınan 2).txt")).unwrap(), "eski");
}

#[test]
fn same_path_twice_restores_right_one() {
    let (w, _t, mut e) = setup();
    let a = w.file("a", "v1");
    clean(&mut e, &[&a]);
    w.file("a", "v2");
    let second = clean(&mut e, &[&a]);
    outcomes(&mut e, second, CollisionChoice::Skip);
    assert_eq!(fs::read_to_string(&a).unwrap(), "v2");
}

#[test]
fn purge_leaves_foreign_items() {
    let (w, t, mut e) = setup();
    let (mine, theirs) = (w.file("a", "abc"), w.file("b", "b"));
    t.put(&theirs).unwrap();
    let op = clean(&mut e, &[&mine]);
    let first = e.purge(op).unwrap();
    assert!(first.freed_bytes >= 3);
    assert_eq!(first.failed, 0);
    assert_eq!(t.list().unwrap().iter().map(|x| &x.original_path).collect::<Vec<_>>(), [&theirs]);
    assert_eq!(e.purge(op).unwrap().freed_bytes, 0);
    assert_eq!(e.history().get(op).unwrap().unwrap().records[0].state, RecordState::Purged);
}

#[test]
fn emptied_trash_reports_gone_but_can_be_retried() {
    let (w, t, mut e) = setup();
    let a = w.file("a", "a");
    let op = clean(&mut e, &[&a]);
    t.empty();
    // Çöpün diski o an takılı olmayabilir; "yok" kalıcı bir karar değildir.
    for _ in 0..2 {
        assert_eq!(outcomes(&mut e, op, CollisionChoice::Skip), [RestoreOutcome::Gone]);
    }
}

#[test]
fn crash_after_put_is_recovered() {
    let (w, t, mut e) = setup();
    let (a, b) = (w.file("a", "a"), w.file("b", "b"));
    t.crash_after_put();
    assert!(catch_unwind(AssertUnwindSafe(|| clean(&mut e, &[&a, &b]))).is_err());
    drop(e);
    let mut e = engine(&w, &t);
    assert_eq!(e.recover_pending().unwrap(), 1);
    let op = e.history().list(1).unwrap().remove(0);
    assert_eq!(op.records[0].state, RecordState::Trashed);
    assert_eq!(op.records[1].state, RecordState::Skipped);
    assert!(op.finished_at.is_some() && b.exists());
    outcomes(&mut e, op.id, CollisionChoice::Skip);
    assert_eq!(fs::read_to_string(&a).unwrap(), "a");
}

#[test]
fn reused_trash_id_never_touches_the_users_file() {
    let (w, t, mut e) = setup();
    let op = clean(&mut e, &[&w.file("tmp/notlar.txt", "geçici")]);
    let id = t.list().unwrap()[0].id.clone();
    t.empty();
    let own = w.file("Documents/notlar.txt", "kullanıcının");
    t.put(&own).unwrap();
    assert_eq!(t.list().unwrap()[0].id, id, "kimlik yeniden kullanılmalı");
    assert_eq!(e.purge(op).unwrap().freed_bytes, 0);
    assert_eq!(t.list().unwrap().len(), 1);
    assert_eq!(outcomes(&mut e, op, CollisionChoice::RestoreAsCopy), [RestoreOutcome::Gone]);
    assert!(!w.home.join("tmp/notlar.txt").exists());
}

#[test]
fn unreadable_trash_stops_before_moving() {
    let (w, t, mut e) = setup();
    let a = w.file("a", "a");
    let it = item(&a);
    let scan = e.register_scan(vec![it.clone()]);
    t.set_list_fails(true);
    assert_eq!(e.clean(&scan, &[it.id], &mut |_, _| {}).unwrap_err(), zeyra_core::CoreError::TrashUnreadable);
    assert!(a.exists());
}

#[test]
fn unlocated_item_is_found_later() {
    let (w, t, mut e) = setup();
    let a = w.file("a", "a");
    let it = item(&a);
    let scan = e.register_scan(vec![it.clone()]);
    let t2 = t.clone();
    t.before_put(move |_| t2.set_list_fails(true));
    let rep = e.clean(&scan, &[it.id], &mut |_, _| {}).unwrap();
    assert_eq!(rep.unlocated, 1);
    assert!(matches!(outcomes(&mut e, rep.op, CollisionChoice::Skip)[..], [RestoreOutcome::Failed(_)]));
    t.set_list_fails(false);
    assert_eq!(outcomes(&mut e, rep.op, CollisionChoice::Skip), [RestoreOutcome::Restored]);
    assert_eq!(fs::read_to_string(&a).unwrap(), "a");
}

#[test]
fn recovery_ignores_what_the_user_deleted() {
    let (w, t, mut e) = setup();
    let (a, rapor) = (w.file("a", "a"), w.file("rapor.txt", "kullanıcının"));
    t.crash_after_put();
    assert!(catch_unwind(AssertUnwindSafe(|| clean(&mut e, &[&a, &rapor]))).is_err());
    drop(e);
    t.put(&rapor).unwrap();
    let mut e = engine(&w, &t);
    assert_eq!(e.recover_pending().unwrap(), 1);
    let op = e.history().list(1).unwrap().remove(0);
    assert_eq!(op.records[1].state, RecordState::Skipped);
    e.purge(op.id).unwrap();
    assert_eq!(t.list().unwrap()[0].original_path, rapor);
}

#[test]
fn partly_purged_item_is_not_called_restored() {
    let (w, t, mut e) = setup();
    let a = w.file("d/a", "a");
    let op = clean(&mut e, &[a.parent().unwrap()]);
    t.fail_next_purge();
    assert_eq!(e.purge(op).unwrap().failed, 1);
    assert_eq!(e.history().get(op).unwrap().unwrap().records[0].state, RecordState::PurgeFailed);
    assert_eq!(outcomes(&mut e, op, CollisionChoice::Skip), [RestoreOutcome::RestoredPartly]);
}

#[test]
fn recovery_does_not_claim_much_later_deletions() {
    let (w, t, mut e) = setup();
    let a = w.file("a", "kullanıcının");
    // Kayıt "taşınıyor" oldu ama taşıma başlamadan uygulama öldü.
    t.before_put(|_| panic!("simulated crash"));
    assert!(catch_unwind(AssertUnwindSafe(|| clean(&mut e, &[&a]))).is_err());
    drop(e);
    let t = FakeTrash::new(&w.root);
    t.put_at(&a, zeyra_core::history::now() + 3600);
    let mut e = engine(&w, &t);
    assert_eq!(e.recover_pending().unwrap(), 0);
    let op = e.history().list(1).unwrap().remove(0);
    e.purge(op.id).unwrap();
    assert_eq!(t.list().unwrap().len(), 1);
}

#[test]
fn restored_copy_name_follows_the_language() {
    let (w, _t, mut e) = setup();
    let a = w.file("a.txt", "eski");
    let op = clean(&mut e, &[&a]);
    w.file("a.txt", "yeni");
    e.set_copy_label("restored");
    assert_eq!(outcomes(&mut e, op, CollisionChoice::RestoreAsCopy), [RestoreOutcome::Restored]);
    assert_eq!(fs::read_to_string(w.home.join("a (restored).txt")).unwrap(), "eski");
}
