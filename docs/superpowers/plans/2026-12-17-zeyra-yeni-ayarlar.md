# Zeyra Yeni Ayarlar: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Kullanıcının 2026-12-17de seçtiği dört ayar: büyük dosya eşiği, açılışta tarama, uyarı eşikleri (disk boş yeri, virüs tanımı yaşı), Zeyra'nın bilgisayarla başlaması.

**Architecture:** Yeni alanlar `Settings`'e eklenir; eski ayar dosyaları varsayılanlarla açılır. Eşikler çekirdekte (`care_summary`, `security`) ve arayüzde (Ana Sayfa, Büyük Dosyalar, açılış taraması) ayardan okunur. "Bilgisayarla başlasın" ayar dosyasında tutulmaz; durum sistemden okunur ve yazılır (Windows: `HKCU\...\Run\Zeyra`; Linux: `~/.config/autostart/zeyra.desktop`), yalnızca bu kullanıcı için.

**Spec:** Ana belge 5.6 ("büyük dosya eşiği") ve kullanıcının 2026-12-17 seçimi.

## Global Constraints

- **Varsayılanlar:** Bugünkü davranış değişmez.
  - Eşik 100 MB.
  - Açılışta tarama açık.
  - Disk boş yer uyarısı %10.
  - Tanım yaşı 7 gün.
- **Seçenekler:**
  - Eşik: 50 MB, 100 MB, 500 MB, 1 GB.
  - Boş yer: %5, %10, %15, %20.
  - Tanım yaşı: 3, 7, 14 gün.
- **Bilgisayarla başlama:**
  - Windows'ta yalnızca `Zeyra` adlı Run değeri yazılır ya da silinir. Başka hiçbir değere dokunulmaz.
  - Linux'ta yalnızca `zeyra.desktop` dosyası yazılır ya da silinir.
  - Değer, çalışan programın tam yolu, tırnak içinde.
- Commit mesajlarına ortak yazar satırı eklenmez.

## Review Focus

1. **Eski ayar dosyası** (yeni alanlar yok): Varsayılanlarla açılır, hiçbir şey sıfırlanmaz.
2. **Başlangıç kaydının hedefi:** Kaydı kapatmak yalnızca Zeyra'nın kendi kaydını siler. Başka bir programın kaydına dokunulmaz.
3. **Açılışta tarama kapalıyken:** Hiçbir tarama kendiliğinden başlamaz; "Tara" düğmesi çalışır.

### Task 1: Çekirdek
- [x] Testler:
  - `old_settings_file_gets_defaults`
  - `large_threshold_changes_care_count` (150 MB dosya: eşik 100'de sayılır, 500'de sayılmaz)
  - `definitions_threshold_from_settings` (`parse_windows(json, 3)` ile 5 gün → Warning)
  - `self_startup_roundtrip` (Windows, geçici kayıt anahtarında: aç → değer tırnaklı yol; kapat → yalnızca o değer gider, komşu değer kalır)
  - `linux_self_startup_file` (geçici klasör)
- [x] `Settings` alanları: `large_threshold_mb: u64`, `scan_on_start: bool`, `low_space_percent: u8`, `definitions_max_days: u32`, el yazımı `Default`.
- [x] `parse_windows(json, max_days)`.
- [x] `care_summary` eşiği ayardan alır.
- [x] `startup::self_entry` modülü: `SelfStartup { run_key: String (HKCU), autostart: PathBuf }`; `enabled(&self) -> bool`, `set(&self, on: bool, exe: &Path) -> Result<(), CoreError>`.
- [x] `App::self_startup() -> bool`, `App::set_self_startup(on) -> Result<(), CoreError>`.
- [x] Tauri komutları ve `api`.
- [x] Commit: `feat: settings for thresholds, scan on start and starting with the computer`

### Task 2: Arayüz
- [x] Testler:
  - `settings_show_new_controls_and_save`
  - `no_scan_on_start_when_off` (açılışta `startScan` çağrılmaz; "Tara" çağırır)
  - `home_uses_low_space_setting` (%12 boş, eşik %15 → uyarı; %10 → uyarı yok)
  - `large_files_default_limit_from_settings`
  - `start_with_computer_toggle` (`setSelfStartup(true)`)
- [x] Ayarlar ekranına üç bölüm eklenir: Tarama, Uyarılar, Başlangıç. Mevcut özel `Select` ve `Switch` kullanılır.
- [x] Commit: `feat: new settings on the settings screen`

### Task 3: Doğrulama
- [x] Ekran görüntüsü.
- [x] Gerçek kayıtta aç ve kapat: Zeyra'nın kaydı eklenip kaldırılır, başka bir kayda dokunulmaz.
- [x] `cargo test --workspace` ve `pnpm --dir ui test`.
- [x] Commit.
