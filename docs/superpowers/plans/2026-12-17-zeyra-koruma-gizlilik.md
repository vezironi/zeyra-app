# Zeyra Koruma ve Gizlilik: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Güvenlik durumunu okuyup göstermek; tarayıcı geçmişini ve çerezlerini dosya olarak bulup geri alınabilir biçimde çöpe taşımak.

**Architecture:** `security.rs` sabit bir sorguyla durumu okur, saf bir ayrıştırıcıyla `SecurityStatus`'a çevirir. `privacy.rs` tarayıcı profillerinde yalnızca izinli dosya adlarını arar ve bunları yeni `ScanSlot::Privacy` taramasına kaydeder. Taşıma ve geri alma mevcut `Engine::clean` ile yapılır. Klasörler `PrivacyDirs` ile verilir ki testler geçici klasörde çalışsın.

**Tech Stack:** Rust (`zeyra-core`), Tauri 2, React + TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-17-koruma-gizlilik-design.md`; ana belge `docs/superpowers/specs/2026-12-16-zeyra-design.md` bölüm 6.

## Global Constraints

- Güvenlik ayarı değiştirilmez. Windows'ta sorgu `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -Command <sabit metin>` ile çalışır; metinde değişken veya kullanıcı girdisi yoktur. Linux'ta `/usr/bin/systemctl is-active ufw` ve `... firewalld`.
- Tanım yaşı uyarı eşiği 7 gün.
- **Tarayıcı dosyaları:** Taşınabilecek dosya adları yalnızca şunlardır:
  - Chromium geçmişi: `History`, `History-journal`, `Visited Links`.
  - Chromium çerezleri: `Network/Cookies`, `Network/Cookies-journal`, `Cookies`, `Cookies-journal`.
  - Firefox çerezleri: `cookies.sqlite`, `cookies.sqlite-wal`, `cookies.sqlite-shm`.
  - Bunların dışında hiçbir dosya öğe olmaz.
- **Kategori ve sınıf:** `Category::BrowserHistory` ve `Category::BrowserCookies`, `Safety::Review`, `Tool::Cleanup`. Hiçbiri önceden seçilmez. `owner` tarayıcı adıdır; tarayıcı açıksa `blocked_by` doludur.
- Gizlilik öğeleri Akıllı Bakım özetine girmez.
- Commit mesajlarına ortak yazar satırı eklenmez.

## Review Focus

1. **Parola veya yer imi dosyası öğe olabilir mi** (`Login Data`, `Bookmarks`, `places.sqlite`, `key4.db`): hiçbiri listelenmez. (Görev 2 testi)
2. **Tarayıcı taramadan sonra açıldı:** taşıma o öğeleri atlar ve nedeni görünür. (Görev 2 testi)
3. **Profil klasörü bir bağlantı (junction/symlink):** izlenmez. (Görev 2 testi)
4. **PowerShell yok, yavaş veya beklenmedik JSON döndürüyor:** ekran "okunamadı" der, uydurmaz. (Görev 1 testi)
5. **Çerez seçiliyken onay "Bütün sitelerden çıkış yapılır" demeli;** yalnızca geçmiş seçiliyken bu cümle çıkmaz. (Görev 4 testi)

---

### Task 1: Güvenlik durumu

**Files:**
- Create: `crates/zeyra-core/src/security.rs`
- Modify: `crates/zeyra-core/src/lib.rs`
- Test: `crates/zeyra-core/tests/security.rs`

**Interfaces:**
- Produces:
  ```rust
  #[derive(Serialize, TS)] pub enum Level { Good, Warning, Problem }
  #[derive(Serialize, TS)] pub enum Check {
      RealTime { on: bool },                       // Defender gerçek zamanlı koruma
      Definitions { days: u32 },                   // > 7 → Warning
      Antivirus { name: String, on: bool, up_to_date: bool },  // Windows Güvenlik Merkezi'ndeki diğerleri
      Firewall { profile: String, on: bool },      // Windows: Domain/Private/Public; Linux: ufw/firewalld
      NoFirewall,                                  // Linux'ta ikisi de etkin değil
  }
  #[derive(Serialize, TS)] pub struct SecurityItem { pub check: Check, pub level: Level }
  #[derive(Serialize, TS)] pub struct SecurityStatus { pub items: Vec<SecurityItem>, pub readable: bool, pub can_open: bool }
  pub fn parse_windows(json: &str) -> Option<Vec<SecurityItem>>  // beklenmedik JSON → None
  pub fn parse_linux(ufw: Option<&str>, firewalld: Option<&str>) -> Vec<SecurityItem>
  impl App { pub fn security(&self) -> SecurityStatus; pub fn open_security(&self) -> Result<(), CoreError> }
  ```
  PowerShell metni tek bir JSON nesnesi yazar: `{ mp: {RealTimeProtectionEnabled, AntivirusSignatureAge}, av: [{displayName, productState}], fw: [{Name, Enabled}] }` (her parça hata verirse `null`). `productState`: `(s >> 12) & 0xF == 1` açık; `(s >> 4) & 0xF == 0` güncel. Defender'ın Güvenlik Merkezi kaydı `av` içinden çıkarılır (`mp` zaten gösterir). `open_security`: Windows `windowsdefender:` adresi (sistemin açıcısıyla), Linux `NotAllowed`. `can_open` = Windows.
- [x] **Step 1: Testleri yaz:** `parses_all_good` (örnek JSON → 3 güvenlik duvarı + gerçek zamanlı + tanımlar, hepsi `Good`); `old_definitions_warn` (9 gün → `Warning`); `off_is_problem` (gerçek zamanlı kapalı, bir profil kapalı → `Problem`); `third_party_av_state` (productState `397568` açık-güncel, `393472` kapalı → `Problem`, `397584` eski → `Warning`); `unexpected_json_is_none` (`"merhaba"`, `{}` eksik alan → `None`); `linux_firewall` (`("active", "inactive")` → ufw `Good`; ikisi `inactive` → `NoFirewall` `Problem`; ikisi `None` → boş); `real_windows_reads` (`#[cfg(windows)]`: `security().readable` ve en az bir öğe).
- [x] **Step 2:** `cargo test -p zeyra-core --test security` → derleme hatası.
- [x] **Step 3: Uygula.**
- [x] **Step 4:** → geçer.
- [x] **Step 5: Commit:** `feat: read the security status`

### Task 2: Tarayıcı izleri

**Files:**
- Create: `crates/zeyra-core/src/privacy.rs`
- Modify: `crates/zeyra-core/src/lib.rs`, `crates/zeyra-core/src/model.rs` (`BrowserHistory`, `BrowserCookies`), `crates/zeyra-core/src/engine.rs` (`ScanSlot::Privacy`), `crates/zeyra-core/src/app.rs` (alan `privacy_dirs`), `ui/src/i18n/{tr,en}.ts`, `ui/src/components/Tile.tsx` (kategori adları ve ikonları)
- Test: `crates/zeyra-core/tests/privacy.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct PrivacyDirs {
      pub chromium: Vec<(String /* Chrome|Edge|Brave */, PathBuf /* User Data veya ~/.config/google-chrome */)>,
      pub firefox: Vec<PathBuf>, // Profiles klasörleri
  }
  impl PrivacyDirs { pub fn current() -> Self } // Windows: %LOCALAPPDATA%\...\User Data, %APPDATA%\Mozilla\Firefox\Profiles; Linux: ~/.config/{google-chrome,microsoft-edge,BraveSoftware/Brave-Browser}, ~/.mozilla/firefox, ~/snap/firefox/common/.mozilla/firefox
  #[derive(Serialize, TS)] pub struct PrivacyScan { pub scan_id: ScanId, pub items: Vec<ItemView> } // label: "Chrome, Default"
  impl App { pub fn with_privacy_dirs(self, d: PrivacyDirs) -> Self; pub fn privacy_scan(&self) -> PrivacyScan; }
  ```
  Chromium profili: `Default` veya `Profile N`. Firefox profili: `Profiles` altındaki her klasör. Bağlantı olan profil veya dosya atlanır. Her dosya ayrı öğedir; `Checker::check(.., Tool::Cleanup)`'tan geçmeyen atlanır.
- [x] **Step 1: Testleri yaz** (`world()` ile, dosyalar `appdata` altında):
  - `finds_only_allowed_files`: profilde `History`, `Network/Cookies`, `Bookmarks`, `Login Data`, `Preferences` → yalnızca ilk ikisi, kategorileriyle.
  - `firefox_cookies_only`: `cookies.sqlite`, `places.sqlite`, `key4.db`, `logins.json` → yalnızca `cookies.sqlite`.
  - `nothing_preselected_and_review`: hepsi `Safety::Review`.
  - `running_browser_blocks`: `with_process_probe` "chrome" → Chrome öğeleri `blocked_by == Some("Chrome")`; Firefox öğeleri değil.
  - `opened_after_scan_is_skipped`: tarama kapalıyken, taşıma sırasında açık → `Skipped(Blocked)`, dosya yerinde.
  - `moves_and_restores`: çerez dosyası taşınır, geri alınır, içerik aynı.
  - `linked_profile_not_followed` (`common::link_dir`): profil bir bağlantı → öğe yok.
- [x] **Step 2:** → derleme hatası.
- [x] **Step 3: Uygula.**
- [x] **Step 4:** `cargo test -p zeyra-core` → geçer; `pnpm --dir ui exec tsc --noEmit` → geçer.
- [x] **Step 5: Commit:** `feat: browser history and cookies as undoable items`

### Task 3: Komutlar

**Files:**
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/main.rs`, `ui/src/api.ts`, `ui/src/api.test.ts`

**Interfaces:**
- Produces: Tauri `security`, `open_security`, `privacy_scan`; `api.security()`, `api.openSecurity()`, `api.privacyScan()`.
- [x] **Step 1:** `api.test.ts`: `privacyScan()` → `invoke("privacy_scan")`. **Step 2:** → başarısız. **Step 3:** uygula. **Step 4:** `pnpm --dir ui test`, `cargo clippy --workspace --all-targets -- -D warnings` → geçer.
- [x] **Step 5: Commit:** `feat: protection and privacy commands`

### Task 4: Koruma ve Gizlilik ekranı

**Files:**
- Create: `ui/src/screens/Privacy.tsx`, `ui/src/screens/Privacy.test.tsx`
- Modify: `ui/src/components/Sidebar.tsx` (`"privacy"`, Uygulamalar'ın altında, `ShieldCheck`), `ui/src/App.tsx`, `ui/src/i18n/{tr,en}.ts`, `ui/src/test-app.tsx`, `ui/src/components/Moving.tsx` (gerekirse onay metnine ek uyarı için `note?: string`)

**Interfaces:**
- Ekran: "Güvenlik" kutusu (satırlar: "Virüs koruması: Açık/Kapalı", "Virüs tanımları: {n} gün önce", "{ad}: Açık/Kapalı/Eski", "Güvenlik duvarı ({profil}): Açık/Kapalı"; seviye rengi; `readable` yanlışsa "Güvenlik durumu okunamadı."; `can_open` ve herhangi bir uyarı/sorun varsa "Windows Güvenlik'i aç"). "Gizlilik" kutusu: tarayıcı-profil gruplarına göre satırlar, her satır bir kategori ("Geçmiş"/"Çerezler", boyut, seçim kutusu; `blockedBy` varsa kapalı ve "Önce {tarayıcı}'yı kapat"). Altta `SelectionBar`; onay mevcut `useMoving`; çerez seçiliyse onayda "Bütün sitelerden çıkış yapılır." Metin girişi: "Kapatılan tarayıcıların geçmişi ve çerezleri. Parolalar ve yer imleri korunur."
- Satır = aynı profil ve kategorideki dosyalar; seçmek o dosyaların hepsini seçer.
- [x] **Step 1: Testleri yaz:** `shows_security_levels`; `unreadable_security`; `groups_by_browser_profile` (History + History-journal tek "Geçmiş" satırı); `nothing_preselected`; `blocked_browser_disabled`; `cookie_warning_only_for_cookies`; `moves_selected_ids` (`moveWarnings` ve `clean` doğru kimliklerle).
- [x] **Step 2:** → başarısız. **Step 3:** uygula. **Step 4:** `pnpm --dir ui test`, `tsc --noEmit` → geçer.
- [x] **Step 5: Commit:** `feat: protection and privacy screen`

### Task 5: Doğrulama

**Files:**
- Create: `docs/dogrulama/2026-12-koruma-gizlilik.md`, `docs/dogrulama/koruma-gizlilik.png`
- Modify: `docs/kararlar-ve-ertelenenler.md`

- [x] **Step 1:** Gerçek uygulamada güvenlik satırlarını Windows Güvenlik uygulamasıyla (PowerShell `Get-MpComputerStatus`, `Get-NetFirewallProfile`) karşılaştır. Gizlilik listesini aç; gerçek tarayıcı dosyalarını taşıma. Ekran görüntüsü.
- [x] **Step 2:** Uçtan uca: geçici sahte Chrome profiliyle (`with_privacy_dirs`) taşı ve geri al — çekirdek testleri bunu yapar; gerçek profile dokunulmaz.
- [x] **Step 3:** Bağımsız denetim (en yetenekli model): Review Focus ve "parola, yer imi veya oturum dosyası taşınabilir mi?".
- [x] **Step 4:** Bulguları testle düzelt; kararları yaz; `cargo test --workspace`, `pnpm --dir ui test`; commit `docs: verification of protection and privacy`.
