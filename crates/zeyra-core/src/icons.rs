//! Uygulama simgeleri. Arayüz yol göndermez; tür ve kimlik gönderir, kaynağı çekirdek kendi son
//! listesinden bulur ve yalnızca okur. Sonuç 32 px PNG (Linux'ta gerekirse SVG) veri adresidir.
use crate::app::{lock, App};
use base64::Engine;
use serde::Deserialize;
use std::path::{Path, PathBuf};
use ts_rs::TS;

/// Bundan büyük resim dosyası okunmaz.
const MAX_IMAGE: u64 = 512 * 1024;
#[cfg(windows)]
const SIZE: u32 = 32;

/// Simgenin nereden okunacağı; arayüze gitmez.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IconSource {
    /// Program, kütüphane, `.ico` veya kısayol; `index` simge sırası (eksiyse kaynak kimliği).
    File { path: PathBuf, index: i32 },
    /// Hazır PNG veya SVG dosyası.
    Image(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IconKind {
    App,
    Startup,
    /// Kimlik: Bilgisayar Sağlığı'ndaki program adı.
    Process,
}

/// `%Ad%` biçimindeki ortam değişkenlerini açar; bilinmeyen değişken olduğu gibi kalır.
fn expand(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        let Some(len) = rest[start + 1..].find('%') else { break };
        let name = &rest[start + 1..start + 1 + len];
        out.push_str(&rest[..start]);
        match std::env::var(name) {
            Ok(v) if !name.is_empty() => out.push_str(&v),
            _ => out.push_str(&rest[start..start + len + 2]),
        }
        rest = &rest[start + len + 2..];
    }
    out.push_str(rest);
    out
}

/// Kurulum kaydındaki `DisplayIcon`: `"yol",sıra`, `yol,sıra` veya yalnızca yol. Göreli yol kabul edilmez.
pub fn parse_display_icon(s: &str) -> Option<IconSource> {
    let s = expand(s.trim());
    // Ağ yolu: erişilemezse liste donar ve sunucuya kimlik doğrulama gider.
    if s.trim_start_matches('"').starts_with("\\\\") || s.trim_start_matches('"').starts_with("//") {
        return None;
    }
    let (path, index) = match s.rsplit_once(',') {
        Some((p, i)) if i.trim().parse::<i32>().is_ok() => (p.trim(), i.trim().parse().unwrap_or(0)),
        _ => (s.as_str(), 0),
    };
    let path = PathBuf::from(path.trim().trim_matches('"'));
    (path.is_absolute() && path.file_name().is_some()).then_some(IconSource::File { path, index })
}

/// Store logosu: bildirilen ad yoksa ölçek varyantları (`.scale-100`, `.targetsize-32` ...).
pub fn store_logo(declared: &Path) -> Option<PathBuf> {
    if declared.is_file() {
        return Some(declared.to_owned());
    }
    let (dir, stem, ext) =
        (declared.parent()?, declared.file_stem()?.to_str()?, declared.extension()?.to_str()?);
    ["scale-100", "scale-125", "scale-150", "scale-200", "targetsize-32", "targetsize-48", "scale-400"]
        .iter()
        .map(|v| dir.join(format!("{stem}.{v}.{ext}")))
        .find(|p| p.is_file())
}

/// Simge temasında adla arama (hicolor ve pixmaps). Ad yol parçası içeremez; mutlak yol doğrudan kullanılır.
pub fn find_named(name: &str, roots: &[PathBuf]) -> Option<PathBuf> {
    let name = name.trim();
    if Path::new(name).is_absolute() {
        return Path::new(name).is_file().then(|| PathBuf::from(name));
    }
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return None;
    }
    let sizes = ["48x48", "64x64", "128x128", "256x256", "32x32"];
    roots.iter().find_map(|root| {
        sizes
            .iter()
            .map(|s| root.join("hicolor").join(s).join("apps").join(format!("{name}.png")))
            .chain([
                root.join("hicolor/scalable/apps").join(format!("{name}.svg")),
                root.join(format!("{name}.png")),
                root.join(format!("{name}.svg")),
            ])
            .find(|p| p.is_file())
    })
}

/// Linux simge kökleri.
pub fn icon_roots() -> Vec<PathBuf> {
    let home = dirs::home_dir().unwrap_or_default();
    vec![
        home.join(".local/share/icons"),
        "/usr/share/icons".into(),
        "/usr/share/pixmaps".into(),
        "/var/lib/flatpak/exports/share/icons".into(),
        home.join(".local/share/flatpak/exports/share/icons"),
    ]
}

fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}

/// Veri adresi; kaynak okunamazsa `None`.
pub fn render(src: &IconSource) -> Option<String> {
    match src {
        IconSource::Image(p) => {
            let meta = std::fs::metadata(p).ok()?;
            if !meta.is_file() || meta.len() > MAX_IMAGE {
                return None;
            }
            let mime = match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
                "png" => "image/png",
                "svg" => "image/svg+xml",
                _ => return None,
            };
            let bytes = std::fs::read(p).ok()?;
            if mime == "image/png" {
                let bytes = plate_light_glyph(&bytes).unwrap_or(bytes);
                let bytes = shrink_png(&bytes).unwrap_or(bytes);
                return Some(data_url(mime, &bytes));
            }
            Some(data_url(mime, &bytes))
        }
        IconSource::File { path, index } => {
            if !path.is_file() {
                return None;
            }
            #[cfg(windows)]
            return win::render_file(path, *index).map(|png| data_url("image/png", &png));
            #[cfg(not(windows))]
            {
                let _ = index;
                None
            }
        }
    }
}

/// Windows'un karo rengi; Store'un beyaz çizimli logoları bunun üstünde gösterilir.
const PLATE: [u8; 3] = [0x2f, 0x6f, 0xe0];

/// Kare PNG'yi RGBA'ya açar (gri tonlu da); kare değilse ya da okunamazsa `None`.
fn square_rgba(bytes: &[u8]) -> Option<(u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    if frame.width != frame.height {
        return None;
    }
    let raw = &buf[..frame.buffer_size()];
    // Gri tonlu logolar da RGBA'ya çevrilir.
    let rgba: Vec<u8> = match frame.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::GrayscaleAlpha => raw.chunks(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        _ => return None,
    };
    Some((frame.width, rgba))
}

/// Arayüz simgeleri en çok 30 px gösterir; 64 px yüksek çözünürlüklü ekranlara yeter.
const SHOWN: u32 = 64;

/// Büyük kare PNG'yi 64 px'e küçültür; küçükse ya da kare değilse `None`.
fn shrink_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let (side, rgba) = square_rgba(bytes)?;
    (side > SHOWN).then(|| encode_png(&scale_rgba(&rgba, side, SHOWN), SHOWN)).flatten()
}

/// Görünen pikselleri neredeyse beyaz olan saydam logoyu renkli karoya oturtur; değilse `None`.
fn plate_light_glyph(bytes: &[u8]) -> Option<Vec<u8>> {
    let (side, rgba) = square_rgba(bytes)?;
    let px = &rgba[..];
    let visible: Vec<&[u8]> = px.chunks(4).filter(|p| p[3] > 32).collect();
    let transparent = px.chunks(4).filter(|p| p[3] < 8).count();
    let light = !visible.is_empty()
        && visible.iter().all(|p| p[0] > 230 && p[1] > 230 && p[2] > 230)
        && transparent * 4 > px.len() / 4;
    if !light {
        return None;
    }
    let mut out = Vec::with_capacity(px.len());
    for p in px.chunks(4) {
        // Beyaz çizim karonun üstüne alfasına göre karıştırılır.
        let a = u16::from(p[3]);
        let mix = |c: u8, k: u8| ((u16::from(c) * a + u16::from(k) * (255 - a)) / 255) as u8;
        out.extend_from_slice(&[mix(p[0], PLATE[0]), mix(p[1], PLATE[1]), mix(p[2], PLATE[2]), 255]);
    }
    encode_png(&out, side)
}

/// Kare RGBA resmi alan ortalamasıyla `out` px'e küçültür (alfa ağırlıklı); büyütmede en yakın piksel.
pub fn scale_rgba(src: &[u8], side: u32, out: u32) -> Vec<u8> {
    let (n, m) = (side as usize, out as usize);
    let mut dst = vec![0u8; m * m * 4];
    let span = |i: usize| {
        let a = i * n / m;
        (a, ((i + 1) * n / m).max(a + 1).min(n))
    };
    for y in 0..m {
        let (y0, y1) = span(y);
        for x in 0..m {
            let (x0, x1) = span(x);
            let (mut r, mut g, mut b, mut a, mut count) = (0u32, 0u32, 0u32, 0u32, 0u32);
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let p = &src[(sy * n + sx) * 4..][..4];
                    let w = u32::from(p[3]);
                    r += u32::from(p[0]) * w;
                    g += u32::from(p[1]) * w;
                    b += u32::from(p[2]) * w;
                    a += w;
                    count += 1;
                }
            }
            let px = &mut dst[(y * m + x) * 4..][..4];
            if let (Some(r), Some(g), Some(b)) = (r.checked_div(a), g.checked_div(a), b.checked_div(a)) {
                px.copy_from_slice(&[r as u8, g as u8, b as u8, (a / count.max(1)) as u8]);
            }
        }
    }
    dst
}

/// Store logosunun `file:///C:/...` adresi; yerel olmayan veya bozuk adreste `None`. Çökmez.
pub fn decode_file_uri(uri: &str) -> Option<PathBuf> {
    let raw = uri.strip_prefix("file:///")?.as_bytes();
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' && i + 2 < raw.len() {
            if let (Some(h), Some(l)) = (hex(raw[i + 1]), hex(raw[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    let path = String::from_utf8_lossy(&out).replace('/', "\\");
    // Yalnızca sürücü harfiyle başlayan yerel yol.
    let b = path.as_bytes();
    (b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| PathBuf::from(path))
}

/// RGBA → PNG.
fn encode_png(rgba: &[u8], size: u32) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, size, size);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().ok()?.write_image_data(rgba).ok()?;
    Some(out)
}

#[cfg(windows)]
mod win {
    use super::{encode_png, scale_rgba, SIZE};
    use std::path::Path;
    use windows::core::HSTRING;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Shell::{
        ExtractIconExW, SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

    /// Dosyadaki simge; kısayolda kabuğun gösterdiği simge.
    pub fn render_file(path: &Path, index: i32) -> Option<Vec<u8>> {
        let wide = HSTRING::from(path.as_os_str());
        let lnk = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"));
        let icon = unsafe {
            if lnk {
                let mut info = SHFILEINFOW::default();
                let ok = SHGetFileInfoW(
                    &wide,
                    FILE_FLAGS_AND_ATTRIBUTES(0),
                    Some(&mut info),
                    std::mem::size_of::<SHFILEINFOW>() as u32,
                    SHGFI_ICON | SHGFI_LARGEICON,
                );
                (ok != 0 && !info.hIcon.is_invalid()).then_some(info.hIcon)
            } else {
                let mut large = HICON::default();
                let n = ExtractIconExW(&wide, index, Some(&mut large), None, 1);
                (n > 0 && !large.is_invalid()).then_some(large)
            }
        }?;
        let png = unsafe { icon_png(icon) };
        unsafe {
            let _ = DestroyIcon(icon);
        }
        png
    }

    /// Simgenin renk bitmap'i 32 bit okunur; alfa yoksa maskeden üretilir.
    unsafe fn icon_png(icon: HICON) -> Option<Vec<u8>> {
        let mut info = ICONINFO::default();
        unsafe { GetIconInfo(icon, &mut info).ok()? };
        // Ölçekli ekranlarda simge 40 veya 48 px gelir; gerçek boyutta okunup küçültülür.
        let side = {
            let mut bm = BITMAP::default();
            let got = unsafe {
                GetObjectW(
                    HGDIOBJ(info.hbmColor.0),
                    std::mem::size_of::<BITMAP>() as i32,
                    Some((&mut bm as *mut BITMAP).cast()),
                )
            };
            if got == 0 || bm.bmWidth <= 0 || bm.bmWidth != bm.bmHeight || bm.bmWidth > 256 {
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
                    let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
                }
                return None;
            }
            bm.bmWidth as u32
        };
        let dc = unsafe { CreateCompatibleDC(None) };
        let read = |bm, bits: &mut Vec<u8>| -> bool {
            let mut bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: side as i32,
                    biHeight: -(side as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            bits.resize((side * side * 4) as usize, 0);
            unsafe {
                GetDIBits(dc, bm, 0, side, Some(bits.as_mut_ptr().cast()), &mut bi, DIB_RGB_COLORS)
                    == side as i32
            }
        };
        let mut color = Vec::new();
        let mut mask = Vec::new();
        let ok = !info.hbmColor.is_invalid() && read(info.hbmColor, &mut color);
        let has_mask = !info.hbmMask.is_invalid() && read(info.hbmMask, &mut mask);
        unsafe {
            let _ = DeleteDC(dc);
            let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
            let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
        }
        if !ok {
            return None;
        }
        let alpha_known = color.chunks(4).any(|p| p[3] != 0);
        let mut rgba = Vec::with_capacity(color.len());
        for (n, p) in color.chunks(4).enumerate() {
            // Maskede beyaz (0 olmayan) saydamdır.
            let a = if alpha_known {
                p[3]
            } else if has_mask && mask[n * 4] != 0 {
                0
            } else {
                255
            };
            rgba.extend_from_slice(&[p[2], p[1], p[0], a]);
        }
        let rgba = if side == SIZE { rgba } else { scale_rgba(&rgba, side, SIZE) };
        encode_png(&rgba, SIZE)
    }
}

impl App {
    /// Kimlik son listede yoksa `None`; yol verilse de okunmaz.
    pub fn icons(&self, kind: IconKind, ids: &[String]) -> Vec<Option<String>> {
        let sources: Vec<Option<IconSource>> = match kind {
            IconKind::App => {
                let listing = lock(&self.app_listing);
                ids.iter()
                    .map(|id| {
                        listing.iter().find(|(_, r)| r.entry.id == *id).and_then(|(_, r)| r.icon.clone())
                    })
                    .collect()
            }
            IconKind::Startup => {
                let listing = lock(&self.startup_listing);
                ids.iter()
                    .map(|id| listing.iter().find(|i| i.id == *id).and_then(|i| i.icon.clone()))
                    .collect()
            }
            IconKind::Process => {
                let known = lock(&self.process_icons);
                ids.iter().map(|id| known.get(id).cloned()).collect()
            }
        };
        sources
            .into_iter()
            .map(|src| {
                let src = src?;
                if let Some(hit) = lock(&self.icon_cache).get(&src) {
                    return hit.clone();
                }
                let made = render(&src);
                lock(&self.icon_cache).insert(src, made.clone());
                made
            })
            .collect()
    }
}
