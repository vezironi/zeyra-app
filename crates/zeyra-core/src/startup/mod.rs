//! Başlangıç öğeleri. Kapatmak silmek değildir: programın kendi kaydına dokunulmaz,
//! yalnızca sistemin "kapalı" işareti yazılır.
use crate::error::CoreError;
use serde::Serialize;
#[cfg(not(windows))]
use std::path::PathBuf;
use ts_rs::TS;

pub mod autostart;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum StartupSource {
    UserRegistry,
    MachineRegistry,
    UserFolder,
    CommonFolder,
    UserAutostart,
    SystemAutostart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StartupItem {
    /// Kaynak ve ad; ör. `hkcu-run:OneDrive`, `autostart:slack.desktop`.
    pub id: String,
    pub name: String,
    pub command: String,
    pub source: StartupSource,
    pub enabled: bool,
    /// Yönetici izni gerekmeden açılıp kapatılabilir.
    pub can_toggle: bool,
}

pub trait StartupBackend: Send + Sync {
    fn list(&self) -> Vec<StartupItem>;
    /// Denetim yapmadan yazar; öğenin hâlâ aynı olduğunu `App` denetler.
    fn set(&self, item: &StartupItem, enabled: bool) -> Result<(), CoreError>;
}

/// Bu sistemin başlangıç öğeleri.
pub fn default_backend() -> Box<dyn StartupBackend> {
    #[cfg(windows)]
    return Box::new(windows::WinStartup::current());
    #[cfg(not(windows))]
    return match autostart::Autostart::current() {
        Some(a) => Box::new(a),
        None => Box::new(autostart::Autostart { user: PathBuf::new(), system: vec![] }),
    };
}
