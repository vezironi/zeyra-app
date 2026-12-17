//! Linux paketleri: apt/dnf (masaüstü girdisi olanlar), Flatpak, Snap. Komutlar sabit yollarla,
//! kabuksuz çalışır; kaldırmadan önce kuru çalıştırmayla silinecek paketlerin tamamı bulunur.
use super::{AppEntry, AppKind, AppRecord, AppSource, Uninstall};
use crate::error::CoreError;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use ts_rs::TS;

const APT_GET: &str = "/usr/bin/apt-get";
const DPKG: &str = "/usr/bin/dpkg";
const DPKG_QUERY: &str = "/usr/bin/dpkg-query";
const RPM: &str = "/usr/bin/rpm";
const DNF: &str = "/usr/bin/dnf";
const FLATPAK: &str = "/usr/bin/flatpak";
const SNAP: &str = "/usr/bin/snap";
const PKEXEC: &str = "/usr/bin/pkexec";
const SNAP_DESKTOP: &str = "/var/lib/snapd/desktop/applications";
/// dnf'te kaldırılması sistemi açılmaz bırakabilecek paketler.
const DNF_PROTECTED: [&str; 8] = ["kernel", "kernel-core", "systemd", "glibc", "dnf", "rpm", "sudo", "bash"];

/// Programı çalıştırır, standart çıktısını verir; çalıştırılamadıysa `None`.
pub trait Runner: Send + Sync {
    fn run(&self, program: &str, args: &[&str]) -> Option<String>;
}

/// Gerçek çalıştırıcı: kabuk yok, çıktı metni olduğu gibi.
pub struct SystemRunner;
impl Runner for SystemRunner {
    fn run(&self, program: &str, args: &[&str]) -> Option<String> {
        let out = std::process::Command::new(program).args(args).env("LC_ALL", "C").output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RemovalPlan {
    /// Silinecek bütün paketler; Windows'ta uygulamanın adı.
    pub removes: Vec<String>,
    /// Silinecekler arasındaki temel sistem paketi; varsa kaldırma engellenir.
    pub blocked_by: Option<String>,
}

pub struct LinuxApps {
    pub runner: Box<dyn Runner>,
    pub desktop_dirs: Vec<PathBuf>,
}

impl LinuxApps {
    pub fn current() -> Self {
        Self { runner: Box::new(SystemRunner), desktop_dirs: vec!["/usr/share/applications".into()] }
    }
}

pub fn parse_dpkg_search(out: &str) -> Vec<(String, PathBuf)> {
    out.lines()
        // "diversion by dash from: /bin/sh" gibi yönlendirme satırları paket sahibi değildir.
        .filter(|l| !l.starts_with("diversion by ") && !l.starts_with("local diversion"))
        .filter_map(|l| l.split_once(": "))
        .filter_map(|(pkgs, path)| {
            let first = pkgs.split(',').next()?.trim();
            // `paket:mimari` biçimi dpkg'nin kendi adıdır; mimari bırakılır.
            Some((first.split(':').next()?.to_owned(), PathBuf::from(path.trim())))
        })
        .collect()
}

pub fn parse_apt_simulate(out: &str) -> Vec<String> {
    out.lines()
        .filter_map(|l| l.strip_prefix("Remv "))
        .filter_map(|r| r.split_whitespace().next())
        .map(|p| p.split(':').next().unwrap_or(p).to_owned())
        .collect()
}

pub fn parse_dnf_assumeno(out: &str) -> Vec<String> {
    let mut inside = false;
    // dnf4 uzun adı tek başına yazıp kalan sütunları alt satıra kaydırır; o alt satırın ilk sözü mimaridir.
    let mut wrapped = false;
    let mut out_list = Vec::new();
    for line in out.lines() {
        if line.starts_with("Removing") {
            inside = true;
            wrapped = false;
        } else if inside && line.starts_with(' ') {
            let words: Vec<&str> = line.split_whitespace().collect();
            if wrapped {
                wrapped = false;
            } else if let Some(p) = words.first() {
                out_list.push((*p).to_owned());
                wrapped = words.len() == 1;
            }
        } else {
            inside = false;
        }
    }
    out_list
}

pub fn parse_flatpak_list(out: &str) -> Vec<(String, String, String)> {
    out.lines()
        .filter_map(|l| {
            let mut f = l.split('\t');
            Some((f.next()?.trim().to_owned(), f.next()?.trim().to_owned(), f.next()?.trim().to_owned()))
        })
        .filter(|(id, _, inst)| !id.is_empty() && (inst == "user" || inst == "system"))
        .collect()
}

pub fn parse_snap_list(out: &str) -> Vec<String> {
    out.lines()
        .skip(1)
        .filter_map(|l| {
            let f: Vec<_> = l.split_whitespace().collect();
            let notes = f.get(5).copied().unwrap_or("-");
            let system =
                notes.split(',').any(|n| matches!(n, "base" | "snapd" | "core" | "gadget" | "kernel"));
            (!f.is_empty() && !system).then(|| f[0].to_owned())
        })
        .collect()
}

/// `[Desktop Entry]` içindeki `Name`; gizli veya uygulama olmayan girdide `None`.
fn desktop_name(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let (mut inside, mut keys) = (false, BTreeMap::new());
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[Desktop Entry]";
        } else if let Some((k, v)) = line.split_once('=').filter(|_| inside) {
            keys.entry(k.trim().to_owned()).or_insert_with(|| v.trim().to_owned());
        }
    }
    let yes = |k: &str| keys.get(k).is_some_and(|v| v == "true");
    let app = keys.get("Type").is_none_or(|t| t == "Application");
    (app && !yes("NoDisplay") && !yes("Hidden")).then(|| keys.get("Name").cloned()).flatten()
}

/// `[Desktop Entry]` içindeki `Icon=`; simge temasında aranır.
fn desktop_icon(path: &Path) -> Option<crate::icons::IconSource> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut inside = false;
    let name = text.lines().map(str::trim).find_map(|l| {
        if l.starts_with('[') {
            inside = l == "[Desktop Entry]";
            return None;
        }
        l.strip_prefix("Icon=").filter(|_| inside).map(str::to_owned)
    })?;
    crate::icons::find_named(&name, &crate::icons::icon_roots()).map(crate::icons::IconSource::Image)
}

fn desktop_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut v: Vec<_> =
        rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "desktop")).collect();
    v.sort();
    v
}

fn record(
    kind: AppKind,
    id: String,
    name: String,
    packages: Vec<String>,
    family: Option<String>,
) -> AppRecord {
    AppRecord {
        entry: AppEntry { id, name, publisher: String::new(), bytes: None, installed: None, kind },
        uninstall: Uninstall::Package(packages),
        install_location: None,
        family,
        icon: None,
    }
}

impl LinuxApps {
    fn system_packages(&self) -> Option<Vec<AppRecord>> {
        let files: Vec<(PathBuf, String)> = self
            .desktop_dirs
            .iter()
            .flat_map(|d| desktop_files(d))
            .filter_map(|p| desktop_name(&p).map(|n| (p, n)))
            .collect();
        if files.is_empty() {
            return Some(vec![]);
        }
        let paths: Vec<String> = files.iter().map(|(p, _)| p.display().to_string()).collect();
        let args = |first: &[&'static str]| -> Vec<String> {
            first.iter().map(|s| s.to_string()).chain(paths.iter().cloned()).collect()
        };
        let call = |program: &str, a: Vec<String>| {
            let refs: Vec<&str> = a.iter().map(String::as_str).collect();
            self.runner.run(program, &refs)
        };
        let (kind, owners): (AppKind, Vec<(String, PathBuf)>) = match call(DPKG, args(&["-S"])) {
            Some(out) => (AppKind::Apt, parse_dpkg_search(&out)),
            None => {
                let out = call(RPM, args(&["-qf", "--qf", "%{NAME}\n"]))?;
                let names: Vec<&str> = out.lines().map(str::trim).collect();
                let ok = |n: &&str| !n.is_empty() && !n.contains(' ');
                let owned = if names.len() == files.len() {
                    files
                        .iter()
                        .zip(names)
                        .filter(|(_, n)| ok(n))
                        .map(|((p, _), n)| (n.to_owned(), p.clone()))
                        .collect()
                } else {
                    // Bir dosyanın birden çok sahibi var: satırlar dosyalarla hizalanmaz; dosya dosya sorulur,
                    // ilk sahip alınır.
                    files
                        .iter()
                        .filter_map(|(p, _)| {
                            let path = p.display().to_string();
                            let one = self.runner.run(RPM, &["-qf", "--qf", "%{NAME}\n", &path])?;
                            let first = one.lines().map(str::trim).find(ok)?.to_owned();
                            Some((first, p.clone()))
                        })
                        .collect()
                };
                (AppKind::Dnf, owned)
            }
        };
        let prefix = if kind == AppKind::Apt { "apt" } else { "dnf" };
        let mut by_package: BTreeMap<String, String> = BTreeMap::new();
        for (pkg, path) in owners {
            if let Some((_, name)) = files.iter().find(|(p, _)| *p == path) {
                by_package.entry(pkg).or_insert_with(|| name.clone());
            }
        }
        Some(
            by_package
                .into_iter()
                .map(|(pkg, name)| {
                    let icon = files.iter().find(|(_, n)| *n == name).and_then(|(p, _)| desktop_icon(p));
                    AppRecord { icon, ..record(kind, format!("{prefix}:{pkg}"), name, vec![pkg], None) }
                })
                .collect(),
        )
    }

    /// Program kurulu değilse boş çıktı; kurulu ama çalışmadıysa `None`.
    fn optional(&self, program: &str, args: &[&str]) -> Option<String> {
        match self.runner.run(program, args) {
            Some(out) => Some(out),
            None if Path::new(program).exists() => None,
            None => Some(String::new()),
        }
    }

    fn flatpaks(&self) -> Option<Vec<AppRecord>> {
        let out = self.optional(FLATPAK, &["list", "--app", "--columns=application,name,installation"])?;
        Some(
            parse_flatpak_list(&out)
                .into_iter()
                .map(|(id, name, inst)| {
                    let icon = crate::icons::find_named(&id, &crate::icons::icon_roots())
                        .map(crate::icons::IconSource::Image);
                    let r = record(
                        AppKind::Flatpak,
                        format!("flatpak:{inst}:{id}"),
                        name,
                        vec![id.clone()],
                        Some(id),
                    );
                    AppRecord { icon, ..r }
                })
                .collect(),
        )
    }

    fn snaps(&self) -> Option<Vec<AppRecord>> {
        let desktop = desktop_files(Path::new(SNAP_DESKTOP));
        Some(
            parse_snap_list(&self.optional(SNAP, &["list"])?)
                .into_iter()
                .filter_map(|n| {
                    let file = desktop
                        .iter()
                        .find(|p| file_stem(p).is_some_and(|s| s.starts_with(&format!("{n}_"))))?;
                    let name = desktop_name(file).unwrap_or_else(|| n.clone());
                    let r = record(AppKind::Snap, format!("snap:{n}"), name, vec![n.clone()], Some(n));
                    Some(AppRecord { icon: desktop_icon(file), ..r })
                })
                .collect(),
        )
    }
}

fn file_stem(p: &Path) -> Option<String> {
    p.file_stem().map(|s| s.to_string_lossy().into_owned())
}

impl AppSource for LinuxApps {
    fn list(&self) -> Option<Vec<AppRecord>> {
        let mut out = self.system_packages()?;
        out.extend(self.flatpaks()?);
        out.extend(self.snaps()?);
        Some(out)
    }
}

/// Linux'un üç ayrı kaynağı. Biri okunamazsa (ör. snap hizmeti çalışmıyor) yalnızca onun uygulamaları
/// eksik kalır; "kaldırıldı mı" denetimi de uygulamanın kendi kaynağına bakar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    System,
    Flatpak,
    Snap,
}

pub struct LinuxPart {
    pub apps: std::sync::Arc<LinuxApps>,
    pub part: Part,
}

impl AppSource for LinuxPart {
    fn list(&self) -> Option<Vec<AppRecord>> {
        match self.part {
            Part::System => self.apps.system_packages(),
            Part::Flatpak => self.apps.flatpaks(),
            Part::Snap => self.apps.snaps(),
        }
    }
}

/// Varsayılan Linux kaynakları: sistem paketleri, flatpak, snap.
pub fn parts(apps: LinuxApps) -> Vec<Box<dyn AppSource>> {
    let apps = std::sync::Arc::new(apps);
    [Part::System, Part::Flatpak, Part::Snap]
        .into_iter()
        .map(|part| Box::new(LinuxPart { apps: apps.clone(), part }) as Box<dyn AppSource>)
        .collect()
}

fn packages(app: &AppRecord) -> &[String] {
    match &app.uninstall {
        Uninstall::Package(p) => p,
        _ => &[],
    }
}

/// Paket adı komutta seçenek gibi okunamaz, boşluk veya denetim karakteri içermez.
fn safe_name(n: &str) -> bool {
    !n.is_empty()
        && !n.starts_with('-')
        && n.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-' | '_' | ':' | '~'))
}

/// Kuru çalıştırma; hiçbir şey kaldırılmaz.
pub fn plan_removal(runner: &dyn Runner, app: &AppRecord) -> Result<RemovalPlan, CoreError> {
    let pkgs = packages(app);
    if pkgs.is_empty() || !pkgs.iter().all(|p| safe_name(p)) {
        return Err(CoreError::NotAllowed);
    }
    let refs: Vec<&str> = pkgs.iter().map(String::as_str).collect();
    let none = || CoreError::Io("package manager gave no answer".into());
    let plan = match app.entry.kind {
        AppKind::Apt => {
            let args: Vec<&str> = ["-s", "remove"].into_iter().chain(refs.iter().copied()).collect();
            let removes = parse_apt_simulate(&runner.run(APT_GET, &args).ok_or_else(none)?);
            let q: Vec<&str> = ["-W", "-f", "${Package}\t${Essential}\t${Priority}\n"]
                .into_iter()
                .chain(removes.iter().map(String::as_str))
                .collect();
            let info = if removes.is_empty() {
                String::new()
            } else {
                runner.run(DPKG_QUERY, &q).unwrap_or_default()
            };
            // Alanı olmayan pakette dpkg boş yazar; bu yüzden sekmeyle bölünür.
            let blocked_by = info.lines().find_map(|l| {
                let f: Vec<&str> = l.split('\t').map(str::trim).collect();
                let essential = f.get(1).is_some_and(|e| *e == "yes");
                let priority = f.get(2).is_some_and(|p| matches!(*p, "required" | "important"));
                (essential || priority).then(|| f[0].to_owned())
            });
            RemovalPlan { removes, blocked_by }
        }
        AppKind::Dnf => {
            let args: Vec<&str> = ["remove", "--assumeno"].into_iter().chain(refs.iter().copied()).collect();
            let removes = parse_dnf_assumeno(&runner.run(DNF, &args).ok_or_else(none)?);
            let blocked_by = removes.iter().find(|p| DNF_PROTECTED.contains(&p.as_str())).cloned();
            RemovalPlan { removes, blocked_by }
        }
        _ => RemovalPlan { removes: pkgs.to_vec(), blocked_by: None },
    };
    if plan.removes.is_empty() {
        return Err(none());
    }
    Ok(plan)
}

/// Kaldırma komutu: program ve ayrı argümanlar; kabuk yok.
pub fn removal_command(app: &AppRecord) -> Option<(String, Vec<String>)> {
    let pkgs = packages(app);
    if pkgs.is_empty() || !pkgs.iter().all(|p| safe_name(p)) {
        return None;
    }
    let with =
        |head: &[&str]| head.iter().map(|s| s.to_string()).chain(pkgs.iter().cloned()).collect::<Vec<_>>();
    Some(match app.entry.kind {
        AppKind::Apt => (PKEXEC.into(), with(&[APT_GET, "remove", "-y"])),
        AppKind::Dnf => (PKEXEC.into(), with(&[DNF, "remove", "-y"])),
        AppKind::Snap => (PKEXEC.into(), with(&[SNAP, "remove"])),
        AppKind::Flatpak => {
            let scope = if app.entry.id.starts_with("flatpak:user:") { "--user" } else { "--system" };
            (FLATPAK.into(), with(&["uninstall", "-y", scope]))
        }
        _ => return None,
    })
}
