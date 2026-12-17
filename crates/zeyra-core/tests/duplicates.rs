mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::duplicates::find;
use zeyra_core::index::{FileRec, UsageKind};
use zeyra_core::scan::CancelToken;

const SIZE: usize = 300_000;

fn rec(p: &Path) -> FileRec {
    let m = fs::metadata(p).unwrap();
    FileRec {
        path: p.into(),
        len: m.len(),
        modified: m.modified().ok(),
        kind: UsageKind::Photos,
        in_project: false,
        hidden: false,
    }
}

fn file(w: &World, name: &str, edit: impl Fn(&mut Vec<u8>)) -> PathBuf {
    let mut data: Vec<u8> = (0..SIZE).map(|i| (i % 251) as u8).collect();
    edit(&mut data);
    let p = w.home.join(name);
    fs::write(&p, data).unwrap();
    p
}

fn run(files: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    let recs: Vec<_> = files.iter().map(|p| rec(p)).collect();
    let groups = find(recs, &CancelToken::new(), &|_, _| {}).unwrap();
    groups.into_iter().map(|g| g.into_iter().map(|f| f.path).collect()).collect()
}

#[test]
fn only_identical_content_is_grouped() {
    let w = world();
    let a = file(&w, "a", |_| {});
    let b = file(&w, "b", |_| {});
    let middle = file(&w, "c", |d| d[SIZE / 2] ^= 1);
    let start = file(&w, "d", |d| d[0] ^= 1);
    let end = file(&w, "e", |d| d[SIZE - 1] ^= 1);
    let longer = file(&w, "f", |d| d.push(0));
    assert_eq!(run(&[a.clone(), middle, start, b.clone(), end, longer]), [vec![a, b]]);
}

#[test]
fn hard_link_is_not_a_copy() {
    let w = world();
    let a = file(&w, "a", |_| {});
    let link = w.home.join("link");
    fs::hard_link(&a, &link).unwrap();
    assert!(run(&[a.clone(), link.clone()]).is_empty());
    let b = file(&w, "b", |_| {});
    assert_eq!(run(&[a, link, b])[0].len(), 2);
}

#[test]
fn biggest_waste_comes_first() {
    let w = world();
    let small: Vec<_> = ["a", "b"].map(|n| w.file(n, &"x".repeat(1000))).into();
    let big: Vec<_> = ["c", "d"].map(|n| w.file(n, &"y".repeat(5000))).into();
    assert_eq!(run(&[small.clone(), big.clone()].concat()), [big, small]);
}

#[test]
fn missing_or_changed_file_is_left_out() {
    let w = world();
    let (a, b) = (file(&w, "a", |_| {}), file(&w, "b", |_| {}));
    let recs = vec![rec(&a), rec(&b)];
    let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
    fs::File::options().write(true).open(&b).unwrap().set_modified(later).unwrap();
    assert!(find(recs, &CancelToken::new(), &|_, _| {}).unwrap().is_empty());
}

#[test]
fn cancel_stops_and_progress_reaches_the_end() {
    let w = world();
    let recs = vec![rec(&file(&w, "a", |_| {})), rec(&file(&w, "b", |_| {}))];
    let last = std::sync::Mutex::new((0, 0));
    find(recs.clone(), &CancelToken::new(), &|d, t| *last.lock().unwrap() = (d, t)).unwrap();
    let (done, total) = *last.lock().unwrap();
    assert!(total > 0 && done == total);
    let cancel = CancelToken::new();
    cancel.cancel();
    assert!(find(recs, &cancel, &|_, _| {}).is_none());
}
