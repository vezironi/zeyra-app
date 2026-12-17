//! Güvenlik durumu; yalnızca okunur, hiçbir ayar değiştirilmez.
use crate::app::App;
use crate::error::CoreError;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

/// Virüs tanımları bundan eskiyse uyarı.
const DEFINITIONS_MAX_DAYS: u64 = 7;

/// Sabit sorgu: değişken veya kullanıcı girdisi içermez. Her parça hata verirse `null`.
#[cfg(windows)]
const QUERY: &str = r#"$mp = try { Get-MpComputerStatus -ErrorAction Stop | Select-Object RealTimeProtectionEnabled, AntivirusSignatureAge } catch { $null }; $av = try { @(Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct -ErrorAction Stop | Select-Object displayName, productState) } catch { $null }; $fw = try { @(Get-NetFirewallProfile -ErrorAction Stop | Select-Object Name, @{n="Enabled";e={[bool]$_.Enabled}}) } catch { $null }; [pscustomobject]@{ mp = $mp; av = $av; fw = $fw } | ConvertTo-Json -Compress -Depth 4"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Level {
    Good,
    Warning,
    Problem,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export)]
pub enum Check {
    /// Defender gerçek zamanlı koruma.
    RealTime { on: bool },
    /// Virüs tanımlarının yaşı.
    Definitions { days: u32 },
    /// Windows Güvenlik Merkezi'ne kayıtlı başka bir virüs programı.
    Antivirus {
        name: String,
        on: bool,
        #[serde(rename = "upToDate")]
        up_to_date: bool,
    },
    /// Windows: Domain, Private, Public; Linux: ufw veya firewalld.
    Firewall { profile: String, on: bool },
    /// Linux'ta hiçbir güvenlik duvarı etkin değil.
    NoFirewall,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SecurityItem {
    pub check: Check,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SecurityStatus {
    pub items: Vec<SecurityItem>,
    /// Durum okunabildi; yanlışsa ekran değer göstermez.
    pub readable: bool,
    /// Sistemin güvenlik uygulaması açılabilir (Windows).
    pub can_open: bool,
}

fn item(check: Check, level: Level) -> SecurityItem {
    SecurityItem { check, level }
}

fn good(on: bool) -> Level {
    if on {
        Level::Good
    } else {
        Level::Problem
    }
}

/// Tek nesne de dizi de olabilir; `null` ise boş.
fn list(v: &Value) -> Vec<&Value> {
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Object(_) => vec![v],
        _ => vec![],
    }
}

/// Beklenmedik çıktıda veya hiçbir parça okunamadıysa `None`.
pub fn parse_windows(json: &str) -> Option<Vec<SecurityItem>> {
    let v: Value = serde_json::from_str(json).ok()?;
    let obj = v.as_object()?;
    let (mp, av, fw) = (
        obj.get("mp").unwrap_or(&Value::Null),
        obj.get("av").unwrap_or(&Value::Null),
        obj.get("fw").unwrap_or(&Value::Null),
    );
    if mp.is_null() && av.is_null() && fw.is_null() {
        return None;
    }
    let mut out = Vec::new();
    let realtime = mp.get("RealTimeProtectionEnabled").and_then(Value::as_bool);
    if let Some(on) = realtime {
        out.push(item(Check::RealTime { on }, good(on)));
    }
    if let Some(days) = mp.get("AntivirusSignatureAge").and_then(Value::as_u64) {
        let level = if days > DEFINITIONS_MAX_DAYS { Level::Warning } else { Level::Good };
        out.push(item(Check::Definitions { days: days.min(u64::from(u32::MAX)) as u32 }, level));
    }
    let others: Vec<(String, bool, bool)> = list(av)
        .into_iter()
        .filter_map(|a| {
            let name = a.get("displayName")?.as_str()?.trim().to_owned();
            let state = a.get("productState")?.as_u64()?;
            Some((name, (state >> 12) & 0xF == 1, (state >> 4) & 0xF == 0))
        })
        // Defender'ın kendi kaydı yukarıda zaten gösterildi.
        .filter(|(name, ..)| !name.ends_with("Defender"))
        .collect();
    for (n, (name, on, up_to_date)) in others.iter().enumerate() {
        let other_on = realtime == Some(true) || others.iter().enumerate().any(|(m, o)| m != n && o.1);
        let level = match (on, up_to_date) {
            (true, true) => Level::Good,
            (true, false) => Level::Warning,
            (false, _) if other_on => Level::Warning,
            (false, _) => Level::Problem,
        };
        out.push(item(Check::Antivirus { name: name.clone(), on: *on, up_to_date: *up_to_date }, level));
    }
    for f in list(fw) {
        let (Some(profile), Some(on)) =
            (f.get("Name").and_then(Value::as_str), f.get("Enabled").and_then(Value::as_bool))
        else {
            continue;
        };
        out.push(item(Check::Firewall { profile: profile.to_owned(), on }, good(on)));
    }
    Some(out)
}

/// `systemctl is-active` çıktıları; ikisi de bilinmiyorsa boş.
pub fn parse_linux(ufw: Option<&str>, firewalld: Option<&str>) -> Vec<SecurityItem> {
    if ufw.is_none() && firewalld.is_none() {
        return vec![];
    }
    let active: Vec<SecurityItem> = [("ufw", ufw), ("firewalld", firewalld)]
        .into_iter()
        .filter(|(_, s)| s.is_some_and(|s| s.trim() == "active"))
        .map(|(name, _)| item(Check::Firewall { profile: name.into(), on: true }, Level::Good))
        .collect();
    if active.is_empty() {
        vec![item(Check::NoFirewall, Level::Problem)]
    } else {
        active
    }
}

impl App {
    pub fn security(&self) -> SecurityStatus {
        #[cfg(windows)]
        {
            let program = std::env::var_os("SystemRoot")
                .map(|r| std::path::Path::new(&r).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
            let out = program.and_then(|p| {
                std::process::Command::new(p)
                    .args(["-NoProfile", "-NonInteractive", "-Command", QUERY])
                    .output()
                    .ok()
            });
            let items = out.and_then(|o| parse_windows(&String::from_utf8_lossy(&o.stdout)));
            SecurityStatus { readable: items.is_some(), items: items.unwrap_or_default(), can_open: true }
        }
        #[cfg(not(windows))]
        {
            let state = |unit: &str| {
                std::process::Command::new("/usr/bin/systemctl")
                    .args(["is-active", unit])
                    .output()
                    .ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            };
            let (ufw, firewalld) = (state("ufw"), state("firewalld"));
            let items = parse_linux(ufw.as_deref(), firewalld.as_deref());
            SecurityStatus { readable: !items.is_empty(), items, can_open: false }
        }
    }

    /// Windows Güvenlik uygulamasını açar; başka sistemde yoktur.
    pub fn open_security(&self) -> Result<(), CoreError> {
        #[cfg(windows)]
        {
            let explorer = std::env::var_os("SystemRoot")
                .map(|r| std::path::Path::new(&r).join("explorer.exe"))
                .ok_or(CoreError::NotAllowed)?;
            std::process::Command::new(explorer)
                .arg("windowsdefender:")
                .spawn()
                .map(|_| ())
                .map_err(|e| CoreError::Io(e.to_string()))
        }
        #[cfg(not(windows))]
        Err(CoreError::NotAllowed)
    }
}
