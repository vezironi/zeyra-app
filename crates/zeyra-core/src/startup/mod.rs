//! Başlangıç öğeleri. Kapatmak silmek değildir: programın kendi kaydına dokunulmaz,
//! yalnızca sistemin "kapalı" işareti yazılır.
use crate::app::{lock, App};
use crate::error::CoreError;
use serde::Serialize;
#[cfg(not(windows))]
use std::path::PathBuf;
use ts_rs::TS;

pub mod autostart;
pub mod self_entry;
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
    /// Simgenin okunacağı yer; arayüze gitmez.
    #[serde(skip)]
    #[ts(skip)]
    pub icon: Option<crate::icons::IconSource>,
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

impl App {
    /// Testler için: başka bir başlangıç kaynağı.
    pub fn with_startup(mut self, startup: Box<dyn StartupBackend>) -> Self {
        self.startup_items = startup;
        self.startup_listing = Default::default();
        self
    }

    /// Ada göre sıralı; değiştirme yalnızca bu listedeki öğelere yapılabilir.
    pub fn startup_items(&self) -> Vec<StartupItem> {
        let mut items = self.startup_items.list();
        items.sort_by_key(|i| (i.name.to_lowercase(), i.id.clone()));
        *lock(&self.startup_listing) = items.clone();
        items
    }

    /// Öğe hemen önce yeniden okunur; listelendiğinden beri değiştiyse hiçbir şey yazılmaz.
    pub fn set_startup(&self, id: &str, enabled: bool) -> Result<StartupItem, CoreError> {
        let listed =
            lock(&self.startup_listing).iter().find(|i| i.id == id).cloned().ok_or(CoreError::ItemChanged)?;
        if !listed.can_toggle {
            return Err(CoreError::NotAllowed);
        }
        let find = || self.startup_items.list().into_iter().find(|i| i.id == id);
        let now = find().ok_or(CoreError::ItemChanged)?;
        if now != listed {
            return Err(CoreError::ItemChanged);
        }
        self.startup_items.set(&now, enabled)?;
        let after = find().ok_or(CoreError::ItemChanged)?;
        if let Some(slot) = lock(&self.startup_listing).iter_mut().find(|i| i.id == id) {
            *slot = after.clone();
        }
        Ok(after)
    }
}
