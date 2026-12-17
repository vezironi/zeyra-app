//! Kurulu uygulamalar. Kaldırma uygulamanın kendi kaldırıcısıyla veya paket yöneticisiyle yapılır;
//! Zeyra programın dosyalarını kendisi silmez. Geri alınamaz.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

pub mod leftovers;
pub mod linux;
#[cfg(windows)]
pub mod store;
pub mod uninstall;
#[cfg(windows)]
pub mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum AppKind {
    Desktop,
    Store,
    Apt,
    Dnf,
    Flatpak,
    Snap,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AppEntry {
    /// Kaynak ve kimlik: `hkcu:{anahtar}`, `hklm:{anahtar}`, `hklm32:{anahtar}`, `store:{aile}`, `apt:{paket}`...
    pub id: String,
    pub name: String,
    pub publisher: String,
    #[ts(type = "number | null")]
    pub bytes: Option<u64>,
    /// `YYYY-MM-DD`
    pub installed: Option<String>,
    pub kind: AppKind,
}

/// Nasıl kaldırılacağı; arayüze gitmez.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uninstall {
    /// Kayıttaki kaldırma komutu, olduğu gibi.
    Command(String),
    /// MSI ürün kodu `{GUID}`; her zaman `msiexec /x` ile.
    Msi(String),
    /// Store paketinin tam adı.
    Store(String),
    /// Linux paket adları.
    Package(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRecord {
    pub entry: AppEntry,
    pub uninstall: Uninstall,
    pub install_location: Option<PathBuf>,
    /// Store paket ailesi veya Linux uygulama kimliği.
    pub family: Option<String>,
    /// Simgenin okunacağı yer; arayüze gitmez.
    pub icon: Option<crate::icons::IconSource>,
}

pub trait AppSource: Send + Sync {
    /// Okunamadıysa `None`: bu, uygulamaların gittiği anlamına gelmez.
    fn list(&self) -> Option<Vec<AppRecord>>;
}

/// Zeyra ile kaldırılan uygulama; kalıntıları bununla aranır.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Removed {
    pub name: String,
    pub publisher: String,
    pub id: String,
    pub family: Option<String>,
    pub install_location: Option<PathBuf>,
    /// Unix saniyesi.
    pub removed_at: i64,
}

/// Bu sistemin uygulama kaynakları.
pub fn default_sources() -> Vec<Box<dyn AppSource>> {
    #[cfg(windows)]
    return vec![Box::new(windows::RegistryApps::current()), Box::new(store::StoreApps)];
    #[cfg(not(windows))]
    return vec![Box::new(linux::LinuxApps::current())];
}
