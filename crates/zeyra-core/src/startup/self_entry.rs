//! Zeyra'nın kendisinin bilgisayarla başlaması. Yalnızca bu kullanıcı için ve yalnızca Zeyra'nın
//! kendi kaydı yazılır veya silinir: Windows'ta `Zeyra` adlı Run değeri, Linux'ta `zeyra.desktop`.
use crate::app::App;
use crate::error::CoreError;
use std::path::{Path, PathBuf};

const NAME: &str = "Zeyra";
const FILE: &str = "zeyra.desktop";

#[cfg(windows)]
fn fail<E: std::fmt::Display>(e: E) -> CoreError {
    CoreError::Io(e.to_string())
}

pub struct SelfStartup {
    /// HKCU altındaki Run anahtarı (Windows); `None` ise autostart klasörü kullanılır.
    pub run_key: Option<String>,
    pub autostart: PathBuf,
}

impl SelfStartup {
    pub fn current() -> Self {
        if cfg!(windows) {
            Self {
                run_key: Some(r"Software\Microsoft\Windows\CurrentVersion\Run".into()),
                autostart: PathBuf::new(),
            }
        } else {
            let config = dirs::config_dir().unwrap_or_default();
            Self { run_key: None, autostart: config.join("autostart") }
        }
    }

    pub fn enabled(&self) -> bool {
        match &self.run_key {
            #[cfg(windows)]
            Some(key) => {
                let user = windows_registry::CURRENT_USER;
                let present = user.open(key).and_then(|k| k.get_string(NAME)).is_ok();
                // Başlangıç ekranı (ve Görev Yöneticisi) kapatınca değeri silmez, işaret koyar.
                let approved = user
                    .open(approved_key(key))
                    .and_then(|k| k.get_bytes(NAME))
                    .map_or(true, |b| b.first().is_none_or(|x| x % 2 == 0));
                present && approved
            }
            #[cfg(not(windows))]
            Some(_) => false,
            None => std::fs::read_to_string(self.autostart.join(FILE)).is_ok_and(|text| {
                let off = |k: &str, v: &str| {
                    text.lines().any(|l| {
                        l.split_once('=')
                            .is_some_and(|(a, b)| a.trim() == k && b.trim().eq_ignore_ascii_case(v))
                    })
                };
                !off("Hidden", "true") && !off("X-GNOME-Autostart-enabled", "false")
            }),
        }
    }

    pub fn set(&self, on: bool, exe: &Path) -> Result<(), CoreError> {
        let io = |e: std::io::Error| CoreError::Io(e.to_string());
        match &self.run_key {
            #[cfg(windows)]
            Some(key) => {
                let k = windows_registry::CURRENT_USER.create(key).map_err(fail)?;
                if on {
                    k.set_string(NAME, format!("\"{}\"", exe.display())).map_err(fail)?;
                    // Başlangıç ekranından kalan "kapalı" işareti açmayı boşa çıkarmasın.
                    match windows_registry::CURRENT_USER.create(approved_key(key)) {
                        Ok(a) if a.get_bytes(NAME).is_ok() => a.remove_value(NAME).map_err(fail),
                        _ => Ok(()),
                    }
                } else if k.get_string(NAME).is_err() {
                    // Değer zaten yok.
                    Ok(())
                } else {
                    k.remove_value(NAME).map_err(fail)
                }
            }
            #[cfg(not(windows))]
            Some(_) => Err(CoreError::NotAllowed),
            None => {
                let file = self.autostart.join(FILE);
                if on {
                    std::fs::create_dir_all(&self.autostart).map_err(io)?;
                    let text = format!(
                        "[Desktop Entry]\nType=Application\nName={NAME}\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n",
                        exe.display()
                    );
                    std::fs::write(&file, text).map_err(io)
                } else if file.is_file() {
                    std::fs::remove_file(&file).map_err(io)
                } else {
                    Ok(())
                }
            }
        }
    }
}

/// `...\CurrentVersion\Run` için `...\CurrentVersion\Explorer\StartupApproved\Run`.
#[cfg(windows)]
fn approved_key(run_key: &str) -> String {
    let base = run_key.strip_suffix(r"\Run").unwrap_or(run_key);
    format!(r"{base}\Explorer\StartupApproved\Run")
}

/// Başlangıca yazılacak yol. AppImage içinde çalışan dosya geçici bir bağlama noktasındadır;
/// kalıcı olan `$APPIMAGE` dosyasıdır.
pub fn launch_path(exe: &Path, appimage: Option<std::ffi::OsString>) -> PathBuf {
    match appimage {
        Some(a) if !a.is_empty() => PathBuf::from(a),
        _ => exe.to_path_buf(),
    }
}

impl App {
    pub fn self_startup(&self) -> bool {
        SelfStartup::current().enabled()
    }

    /// Çalışan programın kendi yolu yazılır.
    pub fn set_self_startup(&self, on: bool) -> Result<(), CoreError> {
        let exe = std::env::current_exe().map_err(|e| CoreError::Io(e.to_string()))?;
        let appimage = if cfg!(windows) { None } else { std::env::var_os("APPIMAGE") };
        SelfStartup::current().set(on, &launch_path(&exe, appimage))
    }
}
