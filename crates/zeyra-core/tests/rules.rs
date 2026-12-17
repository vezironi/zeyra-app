mod common;
use common::*;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use zeyra_core::engine::Engine;
use zeyra_core::history::History;
use zeyra_core::rules::default_rules;
use zeyra_core::scan::*;
use zeyra_core::settings::Settings;
use zeyra_core::trash::FakeTrash;
use zeyra_core::{Category, Outcome, Reason, Safety, ScanItem};

const DAY: Duration = Duration::from_secs(86_400);

fn cx(w: &World) -> ScanContext {
    let local_data = w.appdata.join("Local");
    ScanContext {
        dirs: KnownDirs {
            cache: if cfg!(windows) { local_data.clone() } else { w.home.join(".cache") },
            temp: Some(w.home.join("tmp")),
            cargo_home: w.home.join(".cargo"),
            npm_cache: None,
            pip_cache: None,
            home: w.home.clone(),
            local_data,
        },
        settings: Settings { scan_folders: vec![w.home.join("kod")], ..Default::default() },
        policy: w.policy(),
        cancel: CancelToken::new(),
        now: SystemTime::now(),
        running: vec![],
    }
}

fn scan(cx: &ScanContext) -> Vec<ScanItem> {
    run_scan(&default_rules(), cx, &|_| {}).unwrap()
}

fn of(items: &[ScanItem], c: Category) -> Vec<PathBuf> {
    let mut v: Vec<_> = items.iter().filter(|i| i.category == c).map(|i| i.path.clone()).collect();
    v.sort();
    v
}

/// Chrome profil klasörü (ev klasörüne göre) ve içindeki önbellek.
fn chrome(w: &World) -> PathBuf {
    let profile = if cfg!(windows) {
        "AppData/Local/Google/Chrome/User Data/Default"
    } else {
        ".cache/google-chrome/Default"
    };
    w.file(&format!("{profile}/Cache/Cache_Data/f_01"), "veri");
    w.file(&format!("{profile}/Code Cache/js/x"), "veri");
    for private in ["Cookies", "History", "Login Data", "Local Storage/leveldb/1", "Network/Cookies"] {
        w.file(&format!("{profile}/{private}"), "özel");
    }
    w.home.join(profile)
}

#[test]
fn temp_is_listed_only_after_seven_days() {
    let w = world();
    let f = w.file("tmp/a/b", "b");
    let mut c = cx(&w);
    c.now = SystemTime::now() + 6 * DAY;
    assert!(of(&scan(&c), Category::Temp).is_empty());
    c.now = SystemTime::now() + 8 * DAY;
    assert_eq!(of(&scan(&c), Category::Temp), [f.parent().unwrap()]);
}

#[test]
fn temp_dir_with_one_new_file_is_hidden() {
    let w = world();
    w.file("tmp/a/eski", "x");
    let new = w.file("tmp/a/alt/yeni", "x");
    let mut c = cx(&w);
    c.now = SystemTime::now() + 8 * DAY;
    set_mtime(&new, SystemTime::now() + 5 * DAY);
    assert!(of(&scan(&c), Category::Temp).is_empty());
}

#[test]
fn temp_recently_created_with_old_mtime_is_hidden() {
    // Zip'ten çıkan dosya eski tarih taşır ama yeni oluşmuştur.
    let w = world();
    let f = w.file("tmp/a", "x");
    set_mtime(&f, SystemTime::now() - 90 * DAY);
    assert!(of(&scan(&cx(&w)), Category::Temp).is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn temp_open_file_is_hidden() {
    let w = world();
    let f = w.file("tmp/a/acik", "x");
    let _held = std::fs::File::open(f).unwrap();
    let mut c = cx(&w);
    c.now = SystemTime::now() + 8 * DAY;
    assert!(of(&scan(&c), Category::Temp).is_empty());
}

#[test]
fn browser_lists_caches_and_nothing_private() {
    let w = world();
    let profile = chrome(&w);
    let found = of(&scan(&cx(&w)), Category::BrowserCache);
    assert_eq!(found, [profile.join("Cache"), profile.join("Code Cache")]);
    for private in ["Cookies", "History", "Login Data", "Local Storage", "Network"] {
        assert!(!found.iter().any(|p| profile.join(private).starts_with(p)));
    }
}

#[test]
fn firefox_cache_is_found() {
    let w = world();
    let base =
        if cfg!(windows) { "AppData/Local/Mozilla/Firefox/Profiles" } else { ".cache/mozilla/firefox" };
    let f = w.file(&format!("{base}/ab.default-release/cache2/entries"), "x");
    assert_eq!(of(&scan(&cx(&w)), Category::BrowserCache), [f.parent().unwrap()]);
}

#[test]
fn running_browser_is_blocked() {
    let w = world();
    chrome(&w);
    let mut c = cx(&w);
    c.running = vec![if cfg!(windows) { "Chrome.exe" } else { "chrome" }.into()];
    assert!(scan(&c).iter().all(|i| i.blocked_by.as_deref() == Some("Chrome")));
    c.running = vec!["chromedriver".into()];
    assert!(scan(&c).iter().all(|i| i.blocked_by.is_none()));
}

#[test]
fn browser_started_after_scan_is_skipped() {
    let w = world();
    let profile = chrome(&w);
    let items = scan(&cx(&w));
    let ids: Vec<_> = items.iter().map(|i| i.id.clone()).collect();
    let history = History::open(&w.root.join("h.db")).unwrap();
    let mut e = Engine::new(w.policy(), Box::new(FakeTrash::new(&w.root)), history)
        .with_process_probe(Box::new(|| vec!["chrome".into()]));
    let id = e.register_scan(items);
    let rep = e.clean(&id, &ids, &mut |_, _| {}).unwrap();
    assert_eq!(rep.results.len(), 2);
    assert!(rep.results.iter().all(|r| r.outcome == Outcome::Skipped(Reason::Blocked)));
    assert!(profile.join("Cache").exists());
}

#[test]
fn package_caches_are_found() {
    let w = world();
    let (npm, pip) = if cfg!(windows) {
        ("AppData/Local/npm-cache/_cacache", "AppData/Local/pip/Cache")
    } else {
        (".npm/_cacache", ".cache/pip")
    };
    let mut want = vec![];
    for d in [npm, pip, ".cargo/registry/cache", ".cargo/registry/src"] {
        w.file(&format!("{d}/x/y"), "x");
        want.push(w.home.join(d));
    }
    w.file(".cargo/bin/rg", "araç");
    w.file(".cargo/credentials.toml", "gizli");
    want.sort();
    assert_eq!(of(&scan(&cx(&w)), Category::PackageCache), want);
}

#[test]
fn project_artifacts_need_their_project_file() {
    let w = world();
    w.file("kod/js/package.json", "{}");
    w.file("kod/js/node_modules/a/package.json", "{}");
    w.file("kod/js/node_modules/a/node_modules/b/i.js", "x");
    w.file("kod/yetim/node_modules/a/package.json", "{}");
    w.file("kod/yetim/node_modules/a/node_modules/b/i.js", "x");
    w.file("kod/rs/Cargo.toml", "");
    w.file("kod/rs/target/CACHEDIR.TAG", "x");
    w.file("kod/benim/Cargo.toml", "");
    w.file("kod/benim/target/hedefler.txt", "kullanıcının dosyası");
    w.file("baska/package.json", "{}");
    w.file("baska/node_modules/a", "x");
    assert_eq!(
        of(&scan(&cx(&w)), Category::ProjectArtifacts),
        [w.home.join("kod/js/node_modules"), w.home.join("kod/rs/target")]
    );
}

#[test]
fn unknown_cache_dir_is_ignored() {
    let w = world();
    w.file(".cache/baska/x", "x");
    w.file("AppData/Local/Baska/Cache/x", "x");
    assert!(scan(&cx(&w)).is_empty());
}

#[test]
fn safety_classes() {
    let w = world();
    chrome(&w);
    w.file(".cargo/registry/cache/x", "x");
    w.file("kod/js/package.json", "{}");
    w.file("kod/js/node_modules/a", "x");
    w.file("tmp/a", "x");
    w.file("AppData/Local/CrashDumps/a.dmp", "x");
    w.file("AppData/Local/CrashDumps/not.txt", "x");
    w.file(".cache/thumbnails/a.png", "x");
    let mut c = cx(&w);
    c.now = SystemTime::now() + 8 * DAY;
    let items = scan(&c);
    for i in &items {
        let safe =
            matches!(i.category, Category::BrowserCache | Category::PackageCache | Category::Thumbnails);
        assert_eq!(i.safety == Safety::Safe, safe, "{i:?}");
    }
    let has = |c| !of(&items, c).is_empty();
    assert!(has(Category::Temp) && has(Category::BrowserCache) && has(Category::ProjectArtifacts));
    assert_eq!(has(Category::CrashReports), cfg!(windows));
    assert_eq!(has(Category::Thumbnails), cfg!(target_os = "linux"));
    assert!(!items.iter().any(|i| i.path.ends_with(Path::new("not.txt"))));
}

#[test]
fn own_process_is_seen() {
    let me = std::env::current_exe().unwrap();
    let stem = me.file_stem().unwrap().to_string_lossy()[..5].to_lowercase();
    let all = zeyra_core::rules::running_processes();
    assert!(all.iter().any(|p| p.to_lowercase().starts_with(&stem)), "{all:?}");
}

fn set_mtime(file: &Path, t: SystemTime) {
    std::fs::File::options().write(true).open(file).unwrap().set_modified(t).unwrap();
}

#[test]
fn installed_programs_are_not_project_leftovers() {
    let w = world();
    for app in [
        "AppData/Local/Programs/Editor/resources/app",
        ".vscode/extensions/eklenti",
        "araclar/X/resources/app",
    ] {
        w.file(&format!("{app}/package.json"), "{}");
        w.file(&format!("{app}/node_modules/a"), "x");
    }
    w.file("proje2/package.json", "{}");
    w.file("proje2/node_modules/a", "x");
    let mut c = cx(&w);
    c.settings.scan_folders = vec![w.home.clone()];
    assert_eq!(of(&scan(&c), Category::ProjectArtifacts), [w.home.join("proje2/node_modules")]);
    // Kullanıcı o klasörü özellikle seçtiyse bakılır.
    w.file(".kod/js/package.json", "{}");
    w.file(".kod/js/node_modules/a", "x");
    c.settings.scan_folders = vec![w.home.join(".kod")];
    assert_eq!(of(&scan(&c), Category::ProjectArtifacts), [w.home.join(".kod/js/node_modules")]);
}

#[test]
fn missing_project_folder_is_reported() {
    let w = world();
    let mut c = cx(&w);
    c.settings.scan_folders = vec![w.home.join("takili-degil")];
    let events = std::sync::Mutex::new(vec![]);
    run_scan(&default_rules(), &c, &|e| events.lock().unwrap().push(e)).unwrap();
    assert!(events.into_inner().unwrap().iter().any(|e| matches!(e, ScanEvent::Unreadable(_))));
}

#[test]
fn custom_cache_locations_from_environment() {
    let w = world();
    w.file("ozel-npm/_cacache/x/y", "x");
    w.file("ozel-npm/ayarlar.txt", "dokunulmaz");
    w.file("ozel-pip/http-v2/a", "x");
    w.file("ozel-pip/wheels/b", "x");
    let mut c = cx(&w);
    c.dirs.npm_cache = Some(w.home.join("ozel-npm"));
    c.dirs.pip_cache = Some(w.home.join("ozel-pip"));
    let mut want = vec![w.home.join("ozel-npm/_cacache"), w.home.join("ozel-pip")];
    want.sort();
    assert_eq!(of(&scan(&c), Category::PackageCache), want);

    // pip önbelleği gibi görünmeyen klasör (yanlış ayarlanmış değişken) önerilmez.
    w.file("belgeler/tez.docx", "emek");
    c.dirs.pip_cache = Some(w.home.join("belgeler"));
    assert_eq!(of(&scan(&c), Category::PackageCache), vec![w.home.join("ozel-npm/_cacache")]);
}

#[test]
fn firefox_seen_as_geckomain_is_running() {
    use zeyra_core::rules::is_running;
    assert!(is_running("Firefox", &["GeckoMain".to_string()]));
    assert!(!is_running("Chrome", &["GeckoMain".to_string()]));
}
