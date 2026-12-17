//! Linux paketleri; komut çıktıları örnek metin, her sistemde çalışır.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use zeyra_core::apps::linux::*;
use zeyra_core::apps::{AppEntry, AppKind, AppRecord, AppSource, Uninstall};

/// Programın adına göre sabit çıktı verir ve çağrıları kaydeder.
#[derive(Default)]
struct Fake {
    out: HashMap<&'static str, String>,
    calls: Mutex<Vec<(String, Vec<String>)>>,
}
impl Runner for Fake {
    fn run(&self, program: &str, args: &[&str]) -> Option<String> {
        self.calls.lock().unwrap().push((program.into(), args.iter().map(|s| s.to_string()).collect()));
        let base = program.rsplit('/').next().unwrap();
        self.out.get(base).cloned()
    }
}

fn app(kind: AppKind, id: &str, packages: &[&str]) -> AppRecord {
    AppRecord {
        entry: AppEntry {
            id: id.into(),
            name: "X".into(),
            publisher: String::new(),
            bytes: None,
            installed: None,
            kind,
        },
        uninstall: Uninstall::Package(packages.iter().map(|s| s.to_string()).collect()),
        install_location: None,
        family: None,
        icon: None,
    }
}

#[test]
fn parses_dpkg_search() {
    let out = "firefox: /usr/share/applications/firefox.desktop\nlibreoffice-calc, libreoffice-core: /usr/share/applications/libreoffice-calc.desktop\n";
    assert_eq!(
        parse_dpkg_search(out),
        [
            ("firefox".to_string(), PathBuf::from("/usr/share/applications/firefox.desktop")),
            (
                "libreoffice-calc".to_string(),
                PathBuf::from("/usr/share/applications/libreoffice-calc.desktop")
            ),
        ]
    );
}

#[test]
fn parses_apt_simulate() {
    let out = "Reading package lists...\nThe following packages will be REMOVED:\n  a b\nRemv a [1.0-1]\nRemv b [2:3.4 (jammy)]\n";
    assert_eq!(parse_apt_simulate(out), ["a", "b"]);
}

#[test]
fn parses_dnf_assumeno() {
    let out = "Dependencies resolved.\n=====\n Package   Arch   Version   Repo   Size\n=====\nRemoving:\n firefox   x86_64  120.0-1  @updates  250 M\nRemoving unused dependencies:\n mozilla-filesystem x86_64 1.9-30 @fedora 0\n\nTransaction Summary\n=====\nRemove  2 Packages\n";
    assert_eq!(parse_dnf_assumeno(out), ["firefox", "mozilla-filesystem"]);
}

#[test]
fn parses_flatpak_and_snap() {
    let f = "org.mozilla.firefox\tFirefox\tsystem\ncom.spotify.Client\tSpotify\tuser\n";
    assert_eq!(parse_flatpak_list(f)[1], ("com.spotify.Client".into(), "Spotify".into(), "user".into()));
    let s = "Name      Version  Rev  Tracking  Publisher  Notes\ncore22    2024     1    latest    canonical  base\nsnapd     2.6      2    latest    canonical  snapd\nspotify   1.2      80   stable    spotify    -\n";
    assert_eq!(parse_snap_list(s), ["spotify"]);
}

#[test]
fn apt_plan_lists_extra_packages() {
    let mut f = Fake::default();
    f.out.insert("apt-get", "Remv a [1]\nRemv b [2]\n".into());
    f.out.insert("dpkg-query", "a\t\toptional\nb\t\toptional\n".into());
    let plan = plan_removal(&f, &app(AppKind::Apt, "apt:a", &["a"])).unwrap();
    assert_eq!(plan, RemovalPlan { removes: vec!["a".into(), "b".into()], blocked_by: None });
}

#[test]
fn essential_blocks() {
    // dpkg-query, Essential alanı olmayan pakette boş yazar; alanlar sekmeyle ayrılır.
    for line in ["b\tyes\toptional", "b\t\trequired", "b\t\timportant"] {
        let mut f = Fake::default();
        f.out.insert("apt-get", "Remv a [1]\nRemv b [2]\n".into());
        f.out.insert("dpkg-query", format!("a\t\toptional\n{line}\n"));
        let plan = plan_removal(&f, &app(AppKind::Apt, "apt:a", &["a"])).unwrap();
        assert_eq!(plan.blocked_by.as_deref(), Some("b"), "{line}");
    }
}

#[test]
fn dnf_protected_blocks() {
    let mut f = Fake::default();
    f.out.insert("dnf", "Removing:\n x  x86_64 1 @f 1 M\n systemd x86_64 1 @f 1 M\n\n".into());
    let plan = plan_removal(&f, &app(AppKind::Dnf, "dnf:x", &["x"])).unwrap();
    assert_eq!(plan.blocked_by.as_deref(), Some("systemd"));
}

#[test]
fn commands_have_no_shell() {
    let cases = [
        (
            app(AppKind::Apt, "apt:a", &["a"]),
            "/usr/bin/pkexec",
            vec!["/usr/bin/apt-get", "remove", "-y", "a"],
        ),
        (app(AppKind::Dnf, "dnf:a", &["a"]), "/usr/bin/pkexec", vec!["/usr/bin/dnf", "remove", "-y", "a"]),
        (
            app(AppKind::Flatpak, "flatpak:user:org.x.Y", &["org.x.Y"]),
            "/usr/bin/flatpak",
            vec!["uninstall", "-y", "--user", "org.x.Y"],
        ),
        (
            app(AppKind::Snap, "snap:spotify", &["spotify"]),
            "/usr/bin/pkexec",
            vec!["/usr/bin/snap", "remove", "spotify"],
        ),
    ];
    for (a, program, args) in cases {
        let (p, got) = removal_command(&a).unwrap();
        assert_eq!((p.as_str(), got.iter().map(String::as_str).collect::<Vec<_>>()), (program, args));
    }
}

#[test]
fn option_like_names_are_refused() {
    assert!(removal_command(&app(AppKind::Apt, "apt:-x", &["--purge"])).is_none());
    assert!(removal_command(&app(AppKind::Apt, "apt:a b", &["a b"])).is_none());
}

#[test]
fn lists_desktop_apps_by_package() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_owned();
    std::fs::write(
        dir.join("firefox.desktop"),
        "[Desktop Entry]\nType=Application\nName=Firefox\nExec=firefox\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("gizli.desktop"),
        "[Desktop Entry]\nType=Application\nName=Gizli\nExec=g\nNoDisplay=true\n",
    )
    .unwrap();
    let mut f = Fake::default();
    f.out.insert("dpkg", format!("firefox: {}\n", dir.join("firefox.desktop").display()));
    // Bilgisayarda snap ya da flatpak kurulu olabilir; ikisi de boş liste verir.
    f.out.insert("snap", String::new());
    f.out.insert("flatpak", String::new());
    let apps = LinuxApps { runner: Box::new(f), desktop_dirs: vec![dir] };
    let list = apps.list().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!((list[0].entry.id.as_str(), list[0].entry.name.as_str()), ("apt:firefox", "Firefox"));
    assert_eq!(list[0].entry.kind, AppKind::Apt);
}

#[test]
fn system_packages_do_not_depend_on_snap_or_flatpak() {
    // snap kurulu ama hizmeti çalışmıyorsa (yanıt yok) apt uygulamaları yine listelenir.
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_owned();
    std::fs::write(dir.join("vim.desktop"), "[Desktop Entry]\nType=Application\nName=Vim\nExec=vim\n")
        .unwrap();
    let mut f = Fake::default();
    f.out.insert("dpkg", format!("vim: {}\n", dir.join("vim.desktop").display()));
    let apps = std::sync::Arc::new(LinuxApps { runner: Box::new(f), desktop_dirs: vec![dir] });
    let system = LinuxPart { apps: apps.clone(), part: Part::System };
    let list = system.list().unwrap();
    assert_eq!(list.iter().map(|r| r.entry.id.as_str()).collect::<Vec<_>>(), ["apt:vim"]);
}

#[test]
fn dpkg_diversion_lines_are_skipped() {
    let out = "diversion by dash from: /bin/sh\ndiversion by dash to: /bin/sh.distrib\nvim: /usr/share/applications/vim.desktop\n";
    assert_eq!(
        parse_dpkg_search(out),
        vec![("vim".into(), PathBuf::from("/usr/share/applications/vim.desktop"))]
    );
}

#[test]
fn dnf4_wrapped_names_are_read() {
    let out = "Removing:\n texlive-collection-latexrecommended\n                   noarch   9:svn54074-77.fc39   @fedora   0  \n vim-enhanced   x86_64   2:9.1   @updates   4.0 M\nTransaction Summary\n";
    assert_eq!(
        parse_dnf_assumeno(out),
        vec!["texlive-collection-latexrecommended".to_string(), "vim-enhanced".into()]
    );
}

#[test]
fn rpm_file_with_two_owners_keeps_files_aligned() {
    // İlk dosyanın iki sahibi var; satırlar dosyalarla hizalanmaz, her dosya ayrı sorulur.
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_owned();
    for (f, n) in [("a.desktop", "A"), ("b.desktop", "B")] {
        std::fs::write(dir.join(f), format!("[Desktop Entry]\nType=Application\nName={n}\nExec={n}\n"))
            .unwrap();
    }
    struct Rpm;
    impl Runner for Rpm {
        fn run(&self, program: &str, args: &[&str]) -> Option<String> {
            match program.rsplit('/').next().unwrap() {
                "rpm" if args.len() > 4 => Some("pa1\npa2\npb\n".into()),
                "rpm" if args.last().is_some_and(|f| f.ends_with("a.desktop")) => Some("pa1\npa2\n".into()),
                "rpm" => Some("pb\n".into()),
                "dpkg" => None,
                _ => Some(String::new()),
            }
        }
    }
    let apps = LinuxApps { runner: Box::new(Rpm), desktop_dirs: vec![dir] };
    let mut ids: Vec<String> = apps.list().unwrap().into_iter().map(|r| r.entry.id).collect();
    ids.sort();
    assert_eq!(ids, ["dnf:pa1", "dnf:pb"]);
}
