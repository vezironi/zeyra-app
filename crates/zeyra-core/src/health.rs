//! Bellek, işlemci ve çok kaynak kullanan programlar. Yalnızca okur; program kapatmaz.
use crate::app::{lock, App};
use crate::error::CoreError;
use serde::Serialize;
use std::collections::HashMap;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use ts_rs::TS;

/// Tek bir sürecin ölçümü; `cpu` sysinfo'nun çekirdek başına yüzdesidir.
pub struct Sample {
    pub name: String,
    pub memory: u64,
    pub cpu: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProgramUse {
    pub name: String,
    #[ts(type = "number")]
    pub memory: u64,
    /// Bütün çekirdeklere göre yüzde; ilk örnekte bilinmez.
    pub cpu: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Health {
    #[ts(type = "number")]
    pub memory_total: u64,
    #[ts(type = "number")]
    pub memory_used: u64,
    /// Bütün işlemci, yüzde; ilk örnekte bilinmez.
    pub cpu: Option<f32>,
    /// Belleğe göre büyükten küçüğe.
    pub programs: Vec<ProgramUse>,
    /// Açılabilecek bir görev yöneticisi var.
    pub task_manager: bool,
}

/// Aynı programın süreçlerini birleştirir; belleğe göre büyükten küçüğe.
/// `.exe` uzantısı, harfleri nasıl yazılmış olursa olsun (`.Exe`) atılır.
fn program_name(name: &str) -> &str {
    let n = name.len();
    if n > 4 && name.is_char_boundary(n - 4) && name[n - 4..].eq_ignore_ascii_case(".exe") {
        &name[..n - 4]
    } else {
        name
    }
}

pub fn group(samples: Vec<Sample>, cores: usize, cpu_known: bool) -> Vec<ProgramUse> {
    // Anahtar: küçük harfli, `.exe`'siz ad. Değer: görünen ad, onun belleği, toplamlar.
    let mut by: HashMap<String, (String, u64, u64, f32)> = HashMap::new();
    for s in samples {
        let name = program_name(&s.name);
        let e = by.entry(name.to_lowercase()).or_insert_with(|| (name.to_owned(), 0, 0, 0.0));
        if s.memory > e.1 {
            e.0 = name.to_owned();
            e.1 = s.memory;
        }
        e.2 += s.memory;
        e.3 += s.cpu;
    }
    let cores = cores.max(1) as f32;
    let mut out: Vec<_> = by
        .into_values()
        .map(|(name, _, memory, cpu)| ProgramUse {
            name,
            memory,
            cpu: cpu_known.then(|| (cpu / cores).min(100.0)),
        })
        .collect();
    out.sort_by(|a, b| b.memory.cmp(&a.memory).then_with(|| a.name.cmp(&b.name)));
    out
}

/// Sistemin görev yöneticisi; yoksa `None`.
fn task_manager() -> Option<std::path::PathBuf> {
    find_task_manager(std::env::var_os("PATH"), std::env::var_os("SystemRoot"))
}

/// Windows'ta `SystemRoot\System32\Taskmgr.exe`; Linux'ta PATH'teki mutlak klasörlerde
/// `gnome-system-monitor`. Göreli girdi çalışma klasörünü gösterir; oradaki dosya çalıştırılmaz.
pub fn find_task_manager(
    path: Option<std::ffi::OsString>,
    system_root: Option<std::ffi::OsString>,
) -> Option<std::path::PathBuf> {
    if cfg!(windows) {
        let root = std::path::PathBuf::from(system_root?);
        let p = root.join("System32").join("Taskmgr.exe");
        return (root.is_absolute() && p.is_file()).then_some(p);
    }
    std::env::split_paths(&path?)
        .filter(|d| d.is_absolute())
        .map(|d| d.join("gnome-system-monitor"))
        .find(|p| p.is_file())
}

impl App {
    /// İşlemci oranı iki örnek arasındaki farktan çıkar; ilk çağrıda bilinmez.
    pub fn health(&self) -> Health {
        let mut slot = lock(&self.system);
        let cpu_known = slot.is_some();
        if slot.is_none() {
            *slot = System::new().ok();
        }
        let Some(sys) = slot.as_mut() else {
            return Health {
                memory_total: 0,
                memory_used: 0,
                cpu: None,
                programs: vec![],
                task_manager: false,
            };
        };
        sys.refresh_memory();
        sys.refresh_cpu_usage();
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_memory()
                .with_cpu()
                .with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
        );
        // Her program için en çok bellek kullanan sürecin dosyası; simgesi buradan okunur.
        let mut exes: std::collections::HashMap<String, (u64, std::path::PathBuf)> =
            std::collections::HashMap::new();
        // Linux iş parçacıklarını da görev olarak verir; program listesine yalnızca süreçler girer.
        let processes = || sys.processes().values().filter(|p| p.thread_kind().is_none());
        for p in processes() {
            let name = p.name().to_string_lossy();
            let key = program_name(&name).to_lowercase();
            if let Some(exe) = p.exe().filter(|e| e.is_absolute()) {
                let e = exes.entry(key).or_insert((0, exe.to_owned()));
                if p.memory() >= e.0 {
                    *e = (p.memory(), exe.to_owned());
                }
            }
        }
        let samples = sys
            .processes()
            .values()
            .filter(|p| p.thread_kind().is_none())
            .map(|p| Sample {
                name: p.name().to_string_lossy().into_owned(),
                memory: p.memory(),
                cpu: p.cpu_usage(),
            })
            .collect();
        let programs = group(samples, sys.cpus().len(), cpu_known);
        *lock(&self.process_icons) = programs
            .iter()
            .filter_map(|p| {
                let (_, exe) = exes.get(&p.name.to_lowercase())?;
                Some((p.name.clone(), crate::icons::IconSource::File { path: exe.clone(), index: 0 }))
            })
            .collect();
        Health {
            memory_total: sys.total_memory(),
            memory_used: sys.used_memory(),
            cpu: cpu_known.then(|| sys.global_cpu_usage().clamp(0.0, 100.0)),
            programs,
            task_manager: task_manager().is_some(),
        }
    }

    pub fn open_task_manager(&self) -> Result<(), CoreError> {
        let program = task_manager().ok_or(CoreError::NotAllowed)?;
        std::process::Command::new(program).spawn().map(|_| ()).map_err(|e| CoreError::Io(e.to_string()))
    }
}
