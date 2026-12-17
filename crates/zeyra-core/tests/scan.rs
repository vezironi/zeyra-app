mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use zeyra_core::scan::*;
use zeyra_core::settings::{Loaded, Settings, Theme};
use zeyra_core::{Category, CoreError, Safety};

/// Bir klasörün doğrudan altındaki her şeyi öğe sayan kural.
struct Children(PathBuf);
impl Rule for Children {
    fn category(&self) -> Category {
        Category::Temp
    }
    fn scan(&self, cx: &ScanContext) -> Result<Vec<zeyra_core::ScanItem>, CoreError> {
        let mut out = vec![];
        for e in fs::read_dir(&self.0)? {
            out.extend(cx.item(Category::Temp, Safety::Review, "x", &e?.path())?);
        }
        Ok(out)
    }
}

fn cx(w: &World) -> ScanContext {
    ScanContext {
        dirs: KnownDirs {
            home: w.home.clone(),
            cache: w.home.join(".cache"),
            local_data: w.appdata.clone(),
            temp: Some(w.home.join("tmp")),
            cargo_home: w.home.join(".cargo"),
            npm_cache: None,
            pip_cache: None,
        },
        settings: Settings::default(),
        policy: w.policy(),
        cancel: CancelToken::new(),
        now: SystemTime::now(),
        running: vec![],
    }
}

fn run(w: &World, dir: &Path) -> Vec<PathBuf> {
    let items = run_scan(&[Box::new(Children(dir.into()))], &cx(w), &|_| {}).unwrap();
    items.into_iter().map(|i| i.path).collect()
}

fn dump(root: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let mut v = vec![];
    zeyra_core::safety::walk_tree(root, &mut |p, _| {
        // Dizin listesindeki tarihler Windows'ta gecikmeli; gerçeğini oku.
        let m = fs::symlink_metadata(p).unwrap();
        v.push((p.into(), m.len(), m.modified().unwrap()));
        true
    })
    .unwrap();
    v.sort();
    v
}

#[test]
fn scan_changes_nothing() {
    let w = world();
    w.file("d/a/b", "b");
    let before = dump(&w.root);
    assert_eq!(run(&w, &w.home.join("d")).len(), 1);
    assert_eq!(dump(&w.root), before);
}

#[test]
fn cancel_stops() {
    let w = world();
    w.file("d/a", "a");
    let cx = cx(&w);
    cx.cancel.cancel();
    let r = run_scan(&[Box::new(Children(w.home.join("d")))], &cx, &|_| {});
    assert_eq!(r.unwrap_err(), CoreError::Cancelled);
}

#[test]
fn links_empty_and_excluded_are_not_listed() {
    let w = world();
    let keep = w.file("proje/tamam", "x");
    fs::write(w.home.join("proje/bos"), "").unwrap();
    link_dir(&w.system, &w.home.join("proje/link"));
    fs::write(w.excluded.join("f"), "f").unwrap();
    assert_eq!(run(&w, &w.home.join("proje")), [keep]);
}

#[test]
fn same_path_is_listed_once_and_events_add_up() {
    let w = world();
    w.file("d/a", "abc");
    let d = w.home.join("d");
    let events = Mutex::new(vec![]);
    let rules: Vec<Box<dyn Rule>> = vec![Box::new(Children(d.clone())), Box::new(Children(d))];
    let items = run_scan(&rules, &cx(&w), &|e| events.lock().unwrap().push(e)).unwrap();
    assert_eq!(items.len(), 1);
    let events = events.into_inner().unwrap();
    assert_eq!(events.iter().filter(|e| matches!(e, ScanEvent::Item(_))).count(), 1);
    assert_eq!(events.last(), Some(&ScanEvent::Finished { total: items[0].fingerprint.bytes }));
}

#[test]
fn one_broken_rule_does_not_hide_others() {
    let w = world();
    w.file("d/a", "abc");
    let rules: Vec<Box<dyn Rule>> =
        vec![Box::new(Children(w.home.join("yok"))), Box::new(Children(w.home.join("d")))];
    let events = Mutex::new(vec![]);
    let items = run_scan(&rules, &cx(&w), &|e| events.lock().unwrap().push(e)).unwrap();
    assert_eq!(items.len(), 1);
    assert!(events.into_inner().unwrap().contains(&ScanEvent::Unreadable(1)));
}

#[test]
fn settings_roundtrip() {
    let w = world();
    let p = w.root.join("yeni/settings.json");
    assert_eq!(Settings::load(&p).settings, Settings::default());
    let s = Settings {
        language: Some("tr".into()),
        theme: Theme::Dark,
        excluded: vec![w.home.join("ğ")],
        ..Default::default()
    };
    s.save(&p).unwrap();
    assert_eq!(Settings::load(&p), Loaded { settings: s, was_corrupt: false });
}

#[test]
fn corrupt_settings_are_kept_aside() {
    let w = world();
    let p = w.root.join("settings.json");
    fs::write(&p, "{bozuk").unwrap();
    assert_eq!(Settings::load(&p), Loaded { settings: Settings::default(), was_corrupt: true });
    assert_eq!(fs::read_to_string(w.root.join("settings.json.bak")).unwrap(), "{bozuk");
}

#[test]
fn item_inside_another_item_is_not_counted_twice() {
    let w = world();
    let a = w.file("d/proje/a", "abc");
    let rules: Vec<Box<dyn Rule>> =
        vec![Box::new(Children(a.parent().unwrap().into())), Box::new(Children(w.home.join("d")))];
    let items = run_scan(&rules, &cx(&w), &|_| {}).unwrap();
    assert_eq!(items.len(), 1);
}

#[cfg(windows)]
#[test]
fn cloud_only_content_is_not_listed() {
    let w = world();
    let f = w.file("d/proje/bulutta", "abc");
    let ok =
        std::process::Command::new("attrib").arg("+O").arg(f.to_string_lossy().replace("/", "\\")).status();
    assert!(ok.unwrap().success());
    w.file("d/proje/yerelde", "abc");
    assert!(run(&w, &w.home.join("d")).is_empty());
}
