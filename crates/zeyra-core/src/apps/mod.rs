//! Kurulu uygulamalar. Kaldırma uygulamanın kendi kaldırıcısıyla veya paket yöneticisiyle yapılır;
//! Zeyra programın dosyalarını kendisi silmez. Geri alınamaz.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

pub mod linux;
#[cfg(windows)]
pub mod store;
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
}

pub trait AppSource: Send + Sync {
    fn list(&self) -> Vec<AppRecord>;
}
