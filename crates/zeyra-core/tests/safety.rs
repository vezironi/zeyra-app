mod common;
use common::*;
use std::fs;
use std::path::Path;
use zeyra_core::safety::{fingerprint, revalidate, SafetyPolicy, Tool};
use zeyra_core::Reason;

const NO: Result<(), Reason> = Err(Reason::Protected);

#[test]
fn protects_system() {
    let w = world();
    assert_eq!(w.policy().check(&w.system.join("x.dll"), Tool::Cleanup), NO);
    assert_eq!(w.policy().check(&w.system, Tool::Cleanup), NO);
}

#[test]
fn protects_home_itself_and_above() {
    let w = world();
    assert_eq!(w.policy().check(&w.home, Tool::Cleanup), NO);
    assert_eq!(w.policy().check(&w.root, Tool::Cleanup), NO);
}

#[test]
fn protects_user_root_but_not_its_files() {
    let w = world();
    assert_eq!(w.policy().check(&w.home.join("Documents"), Tool::Browse), NO);
    assert_eq!(w.policy().check(&w.home.join("Documents/a.zip"), Tool::Browse), Ok(()));
}

#[test]
fn app_data_is_open_only_to_cleanup() {
    let w = world();
    assert_eq!(w.policy().check(&w.appdata.join("App/settings"), Tool::Browse), NO);
    assert_eq!(w.policy().check(&w.appdata.join("App/Cache"), Tool::Cleanup), Ok(()));
    assert_eq!(w.policy().check(&w.appdata, Tool::Cleanup), NO);
}

#[test]
fn excluded_descendant_blocks_parent() {
    let w = world();
    let inside = w.excluded.join("f");
    fs::write(&inside, "f").unwrap();
    assert_eq!(w.policy().check(&inside, Tool::Cleanup), NO);
    assert_eq!(w.policy().check(w.excluded.parent().unwrap(), Tool::Cleanup), NO);
}

#[test]
fn similar_prefix_is_not_protected() {
    let w = world();
    let sibling = w.file("proje/node_modules/ozel2/f", "f");
    assert_eq!(w.policy().check(sibling.parent().unwrap(), Tool::Cleanup), Ok(()));
}

#[test]
fn rejects_dotdot_and_relative() {
    let w = world();
    assert_eq!(w.policy().check(&w.home.join("a/../../system"), Tool::Cleanup), NO);
    assert_eq!(w.policy().check(Path::new("a"), Tool::Cleanup), NO);
}

#[test]
fn rejects_links_and_resolves_parents() {
    let w = world();
    let link = w.home.join("link");
    link_dir(&w.system, &link);
    assert_eq!(w.policy().check(&link, Tool::Cleanup), NO);
    assert_eq!(w.policy().check(&link.join("x.dll"), Tool::Cleanup), NO);
}

#[test]
fn rejects_disk_root() {
    let w = world();
    let root = w.home.ancestors().last().unwrap().to_path_buf();
    assert_eq!(w.policy().check(&root, Tool::Cleanup), NO);
}

#[test]
fn home_inside_system_dir_stays_usable() {
    // Fedora Silverblue: /home -> /var/home
    let w = world();
    let f = w.file("f", "f");
    let mut p = w.policy();
    p.system = vec![w.root.clone()];
    assert_eq!(p.check(&f, Tool::Cleanup), Ok(()));
    assert_eq!(p.check(&w.system.join("x.dll"), Tool::Cleanup), NO);
}

#[cfg(windows)]
#[test]
fn windows_ignores_case_and_verbatim_prefix() {
    let w = world();
    let up = w.system.join("x.dll").to_string_lossy().to_uppercase();
    assert_eq!(w.policy().check(Path::new(&up), Tool::Cleanup), NO);
    let mut p = w.policy();
    p.system = vec![format!(r"\\?\{}", w.system.display()).into()];
    assert_eq!(p.check(&w.system.join("x.dll"), Tool::Cleanup), NO);
}

#[test]
fn missing_path_is_reported() {
    let w = world();
    assert_eq!(w.policy().check(&w.home.join("yok"), Tool::Cleanup), Err(Reason::Missing));
}

#[test]
fn current_user_policy_protects_real_places() {
    let p = SafetyPolicy::for_current_user(vec![]);
    let home = dirs::home_dir().unwrap();
    assert_eq!(p.check(&home, Tool::Cleanup), NO);
    let sys = if cfg!(windows) { r"C:\Windows\explorer.exe" } else { "/usr/bin/env" };
    assert_eq!(p.check(Path::new(sys), Tool::Cleanup), NO);
}

#[test]
fn fingerprint_does_not_follow_links() {
    let w = world();
    let big = w.root.join("big");
    fs::create_dir(&big).unwrap();
    fs::write(big.join("1mb"), vec![1u8; 1 << 20]).unwrap();
    let f = w.file("d/small", "abc");
    link_dir(&big, &f.parent().unwrap().join("link"));
    let fp = fingerprint(f.parent().unwrap()).unwrap();
    assert!(fp.bytes < 1 << 20, "{fp:?}");
    assert_eq!(fp.files, 1);
}

#[test]
fn hard_link_kept_elsewhere_frees_nothing() {
    let w = world();
    let store = w.file("store/a", &"x".repeat(200_000));
    fs::create_dir(w.home.join("d")).unwrap();
    fs::hard_link(&store, w.home.join("d/a")).unwrap();
    let fp = fingerprint(&w.home.join("d")).unwrap();
    assert_eq!(fp.bytes, 0);
    assert_eq!(fp.apparent, 200_000);
    fs::hard_link(&store, w.home.join("store/b")).unwrap();
    fs::remove_file(w.home.join("d/a")).unwrap();
    let both = fingerprint(&w.home.join("store")).unwrap();
    assert!((200_000..300_000).contains(&both.bytes), "{both:?}");
}

#[test]
fn revalidate_detects_change() {
    let w = world();
    let f = w.file("d/a", "a");
    let it = item(f.parent().unwrap());
    assert_eq!(revalidate(&it, &w.policy()), Ok(()));
    w.file("d/b", "b");
    assert_eq!(revalidate(&it, &w.policy()), Err(Reason::Changed));
    fs::remove_dir_all(f.parent().unwrap()).unwrap();
    assert_eq!(revalidate(&it, &w.policy()), Err(Reason::Missing));
}

#[test]
fn wide_tree_is_fully_counted() {
    let w = world();
    for i in 0..3000 {
        fs::create_dir_all(w.home.join(format!("wide/{i}"))).unwrap();
    }
    fs::write(w.home.join("wide/2999/f"), "abc").unwrap();
    assert_eq!(fingerprint(&w.home.join("wide")).unwrap().files, 1);
}

#[test]
fn same_size_swap_with_old_date_is_a_change() {
    let w = world();
    let f = w.file("d/a", "bir");
    let it = item(f.parent().unwrap());
    fs::write(&f, "iki").unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(9_000_000);
    fs::File::options().write(true).open(&f).unwrap().set_modified(old).unwrap();
    assert_eq!(revalidate(&it, &w.policy()), Err(Reason::Changed));
}

#[test]
fn item_is_checked_with_its_own_tool() {
    let w = world();
    let mut it = item(&w.appdata.join("App/settings"));
    assert_eq!(revalidate(&it, &w.policy()), Ok(()));
    it.tool = Tool::Browse;
    assert_eq!(revalidate(&it, &w.policy()), NO);
}

#[test]
fn unknown_home_refuses_everything() {
    let w = world();
    let f = w.file("a", "a");
    let mut p = w.policy();
    p.home = Default::default();
    assert_eq!(p.check(&f, Tool::Cleanup), NO);
}

#[cfg(windows)]
#[test]
fn windows_short_and_dotted_names_are_resolved() {
    let w = world();
    let p = SafetyPolicy::for_current_user(vec![]);
    assert_eq!(p.check(Path::new("C:\\Windows."), Tool::Cleanup), NO);
    assert_eq!(p.check(Path::new("C:\\PROGRA~1"), Tool::Cleanup), NO);
    drop(w);
}

#[test]
fn settings_in_home_are_closed_to_browsing() {
    let w = world();
    for rel in [".claude/ayar.json", ".bashrc", "NTUSER.DAT", "ntuser.dat.LOG1"] {
        let p = w.file(rel, "ayar");
        if rel.starts_with('.') || cfg!(windows) {
            assert_eq!(w.policy().check(&p, Tool::Browse), NO, "{rel}");
        }
    }
    assert_eq!(w.policy().check(&w.home.join(".claude"), Tool::Browse), NO);
    // Yalnızca ev klasörünün hemen altı: projedeki `.next` kullanıcının kararıdır.
    let next = w.file("kod/.next/x", "x");
    assert_eq!(w.policy().check(next.parent().unwrap(), Tool::Browse), Ok(()));
    // Temizlik'in tanımlı kategorileri çalışmaya devam eder.
    let cargo = w.file(".cargo/registry/cache/x", "x");
    assert_eq!(w.policy().check(cargo.parent().unwrap(), Tool::Cleanup), Ok(()));
}

#[cfg(windows)]
#[test]
fn files_marked_as_system_are_closed_to_browsing() {
    let w = world();
    let p = w.file("d/sistem.dat", "x");
    let arg = p.to_string_lossy().replace('/', "\\");
    assert!(std::process::Command::new("attrib").args(["+S", &arg]).status().unwrap().success());
    assert_eq!(w.policy().check(&p, Tool::Browse), NO);
}
