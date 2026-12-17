//! Microsoft Store uygulamaları; Windows'un paket yöneticisi arabirimiyle, kabuksuz ve yönetici izni olmadan.
use super::{AppEntry, AppKind, AppRecord, AppSource, Uninstall};
use crate::error::CoreError;
use windows::core::HSTRING;
use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Management::Deployment::PackageManager;

pub struct StoreApps;

/// Paketin logo dosyası; adres `file:///C:/...` biçimindedir.
fn logo(p: &Package) -> Option<crate::icons::IconSource> {
    let uri = p.Logo().ok()?.AbsoluteCanonicalUri().ok()?.to_string();
    let raw = uri.strip_prefix("file:///")?;
    let mut path = String::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    // Yüzde kodlamasını çöz (%20 gibi).
    let mut out = Vec::new();
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(&raw[i + 1..i + 3], 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    path.push_str(&String::from_utf8_lossy(&out).replace('/', "\\"));
    crate::icons::store_logo(std::path::Path::new(&path)).map(crate::icons::IconSource::Image)
}

/// Çatı ve kaynak paketleri ile sistem imzalı (kaldırılamaz) paketler gösterilmez.
/// "Stub" işareti gizleme nedeni değildir: Windows'la gelen Haberler, To Do gibi uygulamalar böyledir.
pub fn visible(is_framework: bool, is_resource: bool, system_signed: bool) -> bool {
    !(is_framework || is_resource || system_signed)
}

/// 1601'den beri 100 ns → `YYYY-MM-DD`.
fn date(ticks: i64) -> Option<String> {
    let secs = ticks / 10_000_000 - 11_644_473_600;
    let days = secs.div_euclid(86_400);
    // Sivil takvim; Howard Hinnant'ın algoritması.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    (secs > 0).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

fn record(p: &Package) -> Option<AppRecord> {
    let shown = visible(
        p.IsFramework().ok()?,
        p.IsResourcePackage().ok()?,
        p.SignatureKind().ok()? == PackageSignatureKind::System,
    );
    if !shown {
        return None;
    }
    let id = p.Id().ok()?;
    let family = id.FamilyName().ok()?.to_string();
    let name = p.DisplayName().ok().map(|s| s.to_string()).filter(|s| !s.is_empty())?;
    Some(AppRecord {
        entry: AppEntry {
            id: format!("store:{family}"),
            name,
            publisher: p.PublisherDisplayName().map(|s| s.to_string()).unwrap_or_default(),
            bytes: None,
            installed: p.InstalledDate().ok().and_then(|d| date(d.UniversalTime)),
            kind: AppKind::Store,
        },
        uninstall: Uninstall::Store(id.FullName().ok()?.to_string()),
        install_location: p.InstalledPath().ok().map(|s| s.to_string().into()),
        family: Some(family),
        icon: logo(p),
    })
}

impl AppSource for StoreApps {
    fn list(&self) -> Option<Vec<AppRecord>> {
        let found =
            PackageManager::new().and_then(|m| m.FindPackagesByUserSecurityId(&HSTRING::new())).ok()?;
        let mut out: Vec<_> = found.into_iter().filter_map(|p| record(&p)).collect();
        out.sort_by(|a, b| a.entry.id.cmp(&b.entry.id));
        out.dedup_by(|a, b| a.entry.id == b.entry.id);
        Some(out)
    }
}

/// Paketi bu kullanıcı için kaldırır; bitene kadar bekler.
pub(crate) fn remove_store(full_name: &str) -> Result<(), CoreError> {
    let io = |e: windows::core::Error| CoreError::Io(e.message());
    let result = PackageManager::new()
        .map_err(io)?
        .RemovePackageAsync(&HSTRING::from(full_name))
        .map_err(io)?
        .join()
        .map_err(io)?;
    match result.ExtendedErrorCode() {
        Ok(code) if code.is_err() => {
            Err(CoreError::Io(result.ErrorText().map(|s| s.to_string()).unwrap_or_default()))
        }
        _ => Ok(()),
    }
}
