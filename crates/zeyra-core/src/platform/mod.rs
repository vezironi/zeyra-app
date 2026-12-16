//! Sisteme özel kod. Diğer modüller yalnızca buradaki ortak adları kullanır.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use windows::*;

use std::fs::Metadata;

/// Sembolik bağlantı veya Windows junction'ı. `meta`, `symlink_metadata` ile alınmış olmalı.
/// Buluttaki OneDrive dosyaları da reparse point'tir ama bağlantı değildir; std bunu ayırır.
pub fn is_link(meta: &Metadata) -> bool {
    meta.file_type().is_symlink()
}

/// Birden çok adı olan dosyanın kimliği ve ad sayısı.
pub struct HardLink {
    pub id: (u64, u64),
    pub links: u64,
}
