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
fn emptied_trash_reports_gone() {
    let (w, t, mut e) = setup();
    let a = w.file("a", "a");
    let op = clean(&mut e, &[&a]);
    t.empty();
    assert_eq!(outcomes(&mut e, op, CollisionChoice::Skip), [RestoreOutcome::Gone]);
    assert_eq!(e.history().get(op).unwrap().unwrap().records[0].state, RecordState::Gone);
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
