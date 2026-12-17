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
pub fn group(samples: Vec<Sample>, cores: usize, cpu_known: bool) -> Vec<ProgramUse> {
    // Anahtar: küçük harfli, `.exe`'siz ad. Değer: görünen ad, onun belleği, toplamlar.
    let mut by: HashMap<String, (String, u64, u64, f32)> = HashMap::new();
    for s in samples {
        let name = s.name.strip_suffix(".exe").or_else(|| s.name.strip_suffix(".EXE")).unwrap_or(&s.name);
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
    if cfg!(windows) {
        return Some("taskmgr.exe".into());
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join("gnome-system-monitor")).find(|p| p.is_file())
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
            ProcessRefreshKind::nothing().with_memory().with_cpu(),
        );
        let samples = sys
            .processes()
            .values()
            .map(|p| Sample {
                name: p.name().to_string_lossy().into_owned(),
                memory: p.memory(),
                cpu: p.cpu_usage(),
            })
            .collect();
        Health {
            memory_total: sys.total_memory(),
            memory_used: sys.used_memory(),
            cpu: cpu_known.then(|| sys.global_cpu_usage().clamp(0.0, 100.0)),
            programs: group(samples, sys.cpus().len(), cpu_known),
            task_manager: task_manager().is_some(),
        }
    }

    pub fn open_task_manager(&self) -> Result<(), CoreError> {
        let program = task_manager().ok_or(CoreError::NotAllowed)?;
        std::process::Command::new(program).spawn().map(|_| ()).map_err(|e| CoreError::Io(e.to_string()))
    }
}
