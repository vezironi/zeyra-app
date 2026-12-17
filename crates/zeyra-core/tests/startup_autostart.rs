//! Linux otomatik başlatma öğeleri; geçici klasörlerle, her sistemde çalışır.
use std::fs;
use std::path::{Path, PathBuf};
use zeyra_core::startup::autostart::Autostart;
use zeyra_core::startup::{StartupBackend, StartupItem, StartupSource};

struct Dirs {
    _tmp: tempfile::TempDir,
    user: PathBuf,
    system: PathBuf,
}

fn dirs() -> Dirs {
    let tmp = tempfile::tempdir().unwrap();
    let (user, system) = (tmp.path().join("user"), tmp.path().join("system"));
    fs::create_dir_all(&user).unwrap();
    fs::create_dir_all(&system).unwrap();
    Dirs { _tmp: tmp, user, system }
}

fn backend(d: &Dirs) -> Autostart {
    Autostart { user: d.user.clone(), system: vec![d.system.clone()] }
}

fn entry(name: &str, extra: &str) -> String {
    format!("[Desktop Entry]\nType=Application\nName={name}\nExec=/usr/bin/{name}\n{extra}")
}

fn put(dir: &Path, file: &str, body: &str) -> PathBuf {
    let p = dir.join(file);
    fs::write(&p, body).unwrap();
    p
}

fn find(b: &Autostart, id: &str) -> StartupItem {
    b.list().into_iter().find(|i| i.id == id).unwrap()
}

#[test]
fn lists_user_and_system() {
    let d = dirs();
    put(&d.user, "a.desktop", &entry("kullanici", ""));
    put(&d.system, "a.desktop", &entry("sistem", ""));
    put(&d.system, "b.desktop", &entry("b", ""));
    let b = backend(&d);
    let items = b.list();
    assert_eq!(items.len(), 2);
    let a = find(&b, "autostart:a.desktop");
    assert_eq!((a.name.as_str(), a.source), ("kullanici", StartupSource::UserAutostart));
    assert_eq!(a.command, "/usr/bin/kullanici");
    let s = find(&b, "autostart:b.desktop");
    assert!(s.enabled && s.can_toggle);
    assert_eq!(s.source, StartupSource::SystemAutostart);
}

#[test]
fn hidden_and_gnome_flag_mean_disabled() {
    let d = dirs();
    put(&d.user, "h.desktop", &entry("h", "Hidden=true\n"));
    put(&d.user, "g.desktop", &entry("g", "X-GNOME-Autostart-enabled=false\n"));
    let b = backend(&d);
    assert!(!find(&b, "autostart:h.desktop").enabled);
    assert!(!find(&b, "autostart:g.desktop").enabled);
}

#[test]
fn disabling_system_item_writes_user_copy() {
    let d = dirs();
    let original = entry("b", "");
    let sys = put(&d.system, "b.desktop", &original);
    let b = backend(&d);
    b.set(&find(&b, "autostart:b.desktop"), false).unwrap();
    assert_eq!(fs::read_to_string(&sys).unwrap(), original, "sistem dosyası değişmez");
    assert!(fs::read_to_string(d.user.join("b.desktop")).unwrap().contains("Hidden=true"));
    let now = find(&b, "autostart:b.desktop");
    assert!(!now.enabled);
    assert_eq!(now.source, StartupSource::UserAutostart);
}

#[test]
fn only_hidden_line_changes() {
    let d = dirs();
    let original = "# kendi notum\n[Desktop Entry]\nName=Not\nExec=not --sessiz\n\n[Desktop Action Yeni]\nName=Yeni\nExec=not --yeni\n";
    let p = put(&d.user, "not.desktop", original);
    let b = backend(&d);
    b.set(&find(&b, "autostart:not.desktop"), false).unwrap();
    b.set(&find(&b, "autostart:not.desktop"), true).unwrap();
    assert_eq!(
        fs::read_to_string(&p).unwrap(),
        "# kendi notum\n[Desktop Entry]\nName=Not\nExec=not --sessiz\nHidden=false\n\n[Desktop Action Yeni]\nName=Yeni\nExec=not --yeni\n"
    );
    assert!(find(&b, "autostart:not.desktop").enabled);
}

#[test]
fn enable_clears_gnome_flag() {
    let d = dirs();
    let p = put(&d.user, "g.desktop", &entry("g", "X-GNOME-Autostart-enabled=false\n"));
    let b = backend(&d);
    b.set(&find(&b, "autostart:g.desktop"), true).unwrap();
    let text = fs::read_to_string(&p).unwrap();
    assert!(text.contains("X-GNOME-Autostart-enabled=true") && text.contains("Hidden=false"), "{text}");
    assert!(find(&b, "autostart:g.desktop").enabled);
}

#[test]
fn invalid_files_are_skipped() {
    let d = dirs();
    put(&d.user, "bos.desktop", "Name=bos\nExec=x\n");
    put(&d.user, "komutsuz.desktop", "[Desktop Entry]\nName=komutsuz\n");
    put(&d.user, "not.txt", &entry("txt", ""));
    assert!(backend(&d).list().is_empty());
}

#[cfg(unix)]
#[test]
fn symlink_is_not_touched() {
    let d = dirs();
    let target = put(&d.system, "hedef.desktop", &entry("hedef", ""));
    std::os::unix::fs::symlink(&target, d.user.join("bag.desktop")).unwrap();
    let b = backend(&d);
    let item = find(&b, "autostart:bag.desktop");
    assert!(!item.can_toggle);
    assert!(b.set(&item, false).is_err());
    assert_eq!(fs::read_to_string(&target).unwrap(), entry("hedef", ""));
}

#[test]
fn relative_user_dir_is_refused() {
    let d = dirs();
    put(&d.system, "b.desktop", &entry("b", ""));
    let b = Autostart { user: PathBuf::from("göreli"), system: vec![d.system.clone()] };
    assert!(b.set(&find(&b, "autostart:b.desktop"), false).is_err());
    assert!(!Path::new("göreli").exists());
}

#[test]
fn failed_write_leaves_the_file_whole() {
    let d = dirs();
    let original = entry("a", "");
    let p = put(&d.user, "a.desktop", &original);
    // Geçici dosyanın yeri doluysa yazım baştan başarısız olur; özgün dosya yarım kalmaz.
    fs::create_dir(d.user.join(".a.desktop.zeyra-tmp")).unwrap();
    let b = backend(&d);
    assert!(b.set(&find(&b, "autostart:a.desktop"), false).is_err());
    assert_eq!(fs::read_to_string(&p).unwrap(), original);
}

#[test]
fn minimal_override_shows_system_item_as_off() {
    let d = dirs();
    put(&d.system, "b.desktop", &entry("b", ""));
    let p = put(&d.user, "b.desktop", "[Desktop Entry]\nHidden=true\n");
    let b = backend(&d);
    let item = find(&b, "autostart:b.desktop");
    assert_eq!((item.name.as_str(), item.command.as_str(), item.enabled), ("b", "/usr/bin/b", false));
    b.set(&item, true).unwrap();
    assert!(find(&b, "autostart:b.desktop").enabled);
    assert_eq!(fs::read_to_string(&p).unwrap(), "[Desktop Entry]\nHidden=false\n");
}

#[test]
fn stale_temp_file_does_not_block_and_read_only_file_is_kept() {
    let d = dirs();
    let p = put(&d.user, "a.desktop", &entry("a", ""));
    fs::write(d.user.join(".a.desktop.zeyra-tmp"), "yarım").unwrap();
    let b = backend(&d);
    b.set(&find(&b, "autostart:a.desktop"), false).unwrap();
    assert!(!find(&b, "autostart:a.desktop").enabled);
    let mut perm = fs::metadata(&p).unwrap().permissions();
    perm.set_readonly(true);
    fs::set_permissions(&p, perm.clone()).unwrap();
    let before = fs::read_to_string(&p).unwrap();
    assert!(b.set(&find(&b, "autostart:a.desktop"), true).is_err());
    assert_eq!(fs::read_to_string(&p).unwrap(), before);
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    fs::set_permissions(&p, perm).unwrap();
}

#[test]
fn crlf_file_keeps_its_line_endings() {
    let d = dirs();
    put(&d.user, "w.desktop", "[Desktop Entry]\r\nType=Application\r\nName=W\r\nExec=w\r\n");
    let b = backend(&d);
    b.set(&find(&b, "autostart:w.desktop"), false).unwrap();
    let text = fs::read_to_string(d.user.join("w.desktop")).unwrap();
    assert_eq!(text, "[Desktop Entry]\r\nType=Application\r\nName=W\r\nExec=w\r\nHidden=true\r\n");
}

#[test]
fn only_the_first_desktop_entry_section_changes() {
    let d = dirs();
    put(&d.user, "z.desktop", "[Desktop Entry]\nName=Z\nExec=z\n\n[Desktop Entry]\nName=Kopya\n");
    let b = backend(&d);
    b.set(&find(&b, "autostart:z.desktop"), false).unwrap();
    let text = fs::read_to_string(d.user.join("z.desktop")).unwrap();
    assert_eq!(text, "[Desktop Entry]\nName=Z\nExec=z\nHidden=true\n\n[Desktop Entry]\nName=Kopya\n");
}

// Yollar Linux'a göre: Windows'ta `/etc/xdg` mutlak sayılmaz.
#[cfg(unix)]
#[test]
fn relative_config_dirs_are_ignored() {
    std::env::set_var("XDG_CONFIG_DIRS", "goreli:/etc/xdg::./nokta");
    let a = Autostart::current().unwrap();
    std::env::remove_var("XDG_CONFIG_DIRS");
    assert_eq!(a.system, vec![PathBuf::from("/etc/xdg/autostart")]);
}

#[cfg(unix)]
#[test]
fn non_utf8_name_cannot_be_toggled() {
    use std::os::unix::ffi::OsStrExt;
    let d = dirs();
    let name = std::ffi::OsStr::from_bytes(b"bozuk\xff.desktop");
    fs::write(d.user.join(name), entry("b", "")).unwrap();
    let b = backend(&d);
    let items = b.list();
    assert_eq!(items.len(), 1);
    assert!(!items[0].can_toggle, "kimlik bozuk; işaret yanlış dosyaya yazılırdı");
}

#[test]
fn crlf_file_without_final_newline_stays_crlf() {
    let d = dirs();
    put(&d.user, "v.desktop", "[Desktop Entry]\r\nName=V\r\nExec=v");
    let b = backend(&d);
    b.set(&find(&b, "autostart:v.desktop"), false).unwrap();
    let text = fs::read_to_string(d.user.join("v.desktop")).unwrap();
    assert_eq!(text, "[Desktop Entry]\r\nName=V\r\nExec=v\r\nHidden=true");
}
