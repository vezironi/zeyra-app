//! Kullanıcı ayarları; okunabilir bir JSON dosyası.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Settings {
    /// `None`: sistem dili.
    pub language: Option<String>,
    pub theme: Theme,
    /// Proje artıklarının arandığı klasörler.
    #[ts(type = "Array<string>")]
    pub scan_folders: Vec<PathBuf>,
    /// Hiçbir aracın dokunamayacağı klasörler.
    #[ts(type = "Array<string>")]
    pub excluded: Vec<PathBuf>,
    pub onboarded: bool,
    /// Büyük Dosyalar ve Ana Sayfa sayımının başladığı boyut (MB).
    #[ts(type = "number")]
    pub large_threshold_mb: u64,
    /// Açılınca önbellek taraması kendiliğinden yapılsın.
    pub scan_on_start: bool,
    /// Diskte bundan az boş yer kalınca (yüzde) Ana Sayfa uyarır.
    pub low_space_percent: u8,
    /// Virüs tanımları bundan eskiyse (gün) uyarı.
    pub definitions_max_days: u32,
    /// Yeni sürüm açılışta kendiliğinden indirilip kurulsun.
    pub auto_update: bool,
}

/// Eski ayar dosyasında olmayan alanlar bugünkü davranışla açılır.
impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            theme: Theme::default(),
            scan_folders: vec![],
            excluded: vec![],
            onboarded: false,
            large_threshold_mb: 100,
            scan_on_start: true,
            low_space_percent: 10,
            definitions_max_days: 7,
            auto_update: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub settings: Settings,
    /// Dosya okunamadı; bozuksa `.bak` olarak ayrıldı. Hariç tutulan klasörler de
    /// kaybolduğu için kullanıcıya söylenmelidir.
    pub was_corrupt: bool,
}

impl Settings {
    pub fn load(path: &Path) -> Loaded {
        let fresh = |was_corrupt| Loaded { settings: Self::default(), was_corrupt };
        let read = || std::fs::read(path);
        let mut content = read();
        // Yedekleme veya virüs tarayıcısı dosyayı kısa süre tutabilir.
        for _ in 0..5 {
            match &content {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    content = read();
                }
                _ => break,
            }
        }
        match content {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => fresh(false),
            Err(_) => fresh(true),
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(settings) => Loaded { settings, was_corrupt: false },
                Err(_) => {
                    let _ = set_aside(path);
                    fresh(true)
                }
            },
        }
    }

    /// Yarıda kalan yazma eski ayarları bozmasın diye önce yanına yazar.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = sibling(path, ".tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(tmp, path)
    }
}

/// Dosyayı `.bak` adına taşır; eski yedeklerin üzerine yazmaz.
pub(crate) fn set_aside(path: &Path) -> std::io::Result<()> {
    let free = std::iter::once(".bak".to_string())
        .chain((1..).map(|n| format!(".{n}.bak")))
        .map(|suffix| sibling(path, &suffix))
        .find(|p| p.symlink_metadata().is_err());
    std::fs::rename(path, free.unwrap_or_else(|| sibling(path, ".bak")))
}

pub(crate) fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    name.into()
}
