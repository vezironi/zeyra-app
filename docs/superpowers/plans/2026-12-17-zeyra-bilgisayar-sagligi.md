# Zeyra Bilgisayar Sağlığı: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bellek, işlemci ve çok kaynak kullanan programları gösteren; başlangıç öğelerini silmeden, yönetici izni istemeden açıp kapatan ekran.

**Architecture:** `health.rs` `sysinfo` ile örnek alır ve süreçleri program adına göre birleştirir. `startup/` iki arka uçtan oluşur: `autostart.rs` (Linux `.desktop`, saf dosya işi, her sistemde test edilir) ve `windows.rs` (kayıt defteri ve Başlangıç klasörleri; test kendi geçici kayıt anahtarını kullanır). `App` son listeyi tutar; arayüz yol değil öğe kimliği yollar ve değiştirmeden önce öğe yeniden okunur.

**Tech Stack:** Rust (`zeyra-core`, `sysinfo` 0.40, `windows-registry` 0.101), Tauri 2, React + TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-17-bilgisayar-sagligi-design.md`; ana belge `docs/superpowers/specs/2026-12-16-zeyra-design.md` bölüm 6.

## Global Constraints

- Program kapatılmaz; başlangıç öğesi silinmez; programın kendi kaydı (Run değeri, kısayol, sistem `.desktop` dosyası) değiştirilmez.
- Windows'ta açık/kapalı yalnızca `Explorer\StartupApproved\{Run, Run32, StartupFolder}` işaretiyle: ilk bayt tek sayı kapalı, çift sayı veya değer yok açık. Kapatma 12 bayt yazar: `03 00 00 00` + 8 baytlık FILETIME (şimdi). Açma 12 bayt yazar: `02` + 11 sıfır.
- HKLM ve ortak Başlangıç klasörü öğeleri gösterilir, `can_toggle = false`; değiştirme isteği `CoreError::NotAllowed`.
- Linux'ta kapatma `Hidden=true` yazar; açma `Hidden=false` yazar ve varsa `X-GNOME-Autostart-enabled=false` satırını `true` yapar. `/etc/xdg/autostart` öğesi kullanıcı klasörüne aynı adlı kopya yazılarak değiştirilir; sistem dosyasına dokunulmaz.
- Sembolik bağlantı olan `.desktop` dosyası izlenmez ve değiştirilmez (`can_toggle = false`).
- Değiştirmeden hemen önce öğe yeniden okunur; komut veya açık/kapalı durumu listedekinden farklıysa ya da öğe yoksa `CoreError::ItemChanged`, hiçbir şey yazılmaz.
- Yenileme aralığı 2 sn; listede 8 program. İşlemci yüzdesi bütün çekirdeklere göredir (0-100).
- Bütün metinler Türkçe ve İngilizce; denetimler özeldir (aç/kapa düğmesi keyra-app `Toggle`'ının karşılığı).
- Commit mesajlarına ortak yazar satırı eklenmez.

## Review Focus

1. **Liste ile değiştirme arasında öğe değişti** (program güncellendi, kullanıcı Görev Yöneticisi'nden kapattı): hiçbir şey yazılmaz, ekran "Öğe değişmiş, liste yenilendi" der. (Görev 4 testi)
2. **Windows'ta kapatılıp yeniden açılan öğe:** Run değeri baytı baytına aynı kalır; yalnızca işaret değişir. (Görev 3 testi)
3. **Linux'ta kullanıcının kendi `.desktop` dosyası:** yalnızca `Hidden` satırı değişir, diğer satırlar ve sıraları korunur. (Görev 2 testi)
4. **Yönetici gerektiren öğe:** düğmesi kapalıdır, nedeni yazar; çekirdek de reddeder. (Görev 3, 4, 5 testleri)
5. **İlk örnekte işlemci bilinmiyor:** "0 %" değil boş gösterilir; program listesi bellekle dolar. (Görev 1 ve 5 testleri)

---

### Task 1: Bellek, işlemci, programlar

**Files:**
- Create: `crates/zeyra-core/src/health.rs`
- Modify: `crates/zeyra-core/src/lib.rs`, `crates/zeyra-core/src/app.rs` (alan: `system: Mutex<Option<sysinfo::System>>`)
- Test: `crates/zeyra-core/tests/health.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct Sample { pub name: String, pub memory: u64, pub cpu: f32 } // cpu: sysinfo'nun çekirdek başına yüzdesi
  #[derive(Serialize, TS)] pub struct ProgramUse { pub name: String, #[ts(type="number")] pub memory: u64, pub cpu: Option<f32> }
  #[derive(Serialize, TS)] pub struct Health {
      #[ts(type="number")] pub memory_total: u64, #[ts(type="number")] pub memory_used: u64,
      pub cpu: Option<f32>,          // ilk örnekte None
      pub programs: Vec<ProgramUse>, // belleğe göre büyükten küçüğe, hepsi
      pub task_manager: bool,        // açılabilecek bir görev yöneticisi var mı
  }
  pub fn group(samples: Vec<Sample>, cores: usize, cpu_known: bool) -> Vec<ProgramUse>
  impl App { pub fn health(&self) -> Health; pub fn open_task_manager(&self) -> Result<(), CoreError> }
  ```
  `group`: ad `.exe` sonekinden arındırılır, büyük/küçük harf fark etmeden birleştirilir; görünen ad en çok bellek kullanan sürecinki; işlemci = toplam / `cores`, en çok 100; `cpu_known` yanlışsa `None`. Görev yöneticisi: Windows `taskmgr.exe`; Linux `PATH`'te `gnome-system-monitor`, yoksa `task_manager = false` ve `open_task_manager` `NotAllowed`.

- [ ] **Step 1: Testleri yaz:**
  - `merges_processes_of_one_program`: `chrome.exe` 100 MB/%40, `Chrome.exe` 50 MB/%20, `code` 70 MB; 4 çekirdek → `[{chrome, 150 MB, Some(15.0)}, {code, 70 MB, ..}]`.
  - `cpu_is_capped`: 2 çekirdek, iki süreç %150+%150 → `Some(100.0)`.
  - `first_sample_has_no_cpu`: `cpu_known = false` → her `cpu` `None`.
  - `real_system_is_read`: `health()` iki kez; `memory_total > 0`, `memory_used <= memory_total`, ilk `cpu == None`, ikinci `Some(x)` ve `0.0 <= x <= 100.0`, `programs` boş değil.
- [ ] **Step 2:** `cargo test -p zeyra-core --test health` → derleme hatası.
- [ ] **Step 3: Uygula.** `sysinfo` özelliklerine gerekirse `"system"` dışında ekleme yapma; bellek ve süreçler bu özellikte.
- [ ] **Step 4:** `cargo test -p zeyra-core --test health` → geçer.
- [ ] **Step 5: Commit:** `feat: memory, processor and busiest programs`

### Task 2: Başlangıç öğeleri ve Linux otomatik başlatma

**Files:**
- Create: `crates/zeyra-core/src/startup/mod.rs`, `crates/zeyra-core/src/startup/autostart.rs`
- Modify: `crates/zeyra-core/src/lib.rs`, `crates/zeyra-core/src/error.rs` (`ItemChanged`)
- Test: `crates/zeyra-core/tests/startup_autostart.rs`

**Interfaces:**
- Produces:
  ```rust
  #[derive(Serialize, TS)] pub enum StartupSource { UserRegistry, MachineRegistry, UserFolder, CommonFolder, UserAutostart, SystemAutostart }
  #[derive(Clone, Serialize, TS)] pub struct StartupItem {
      pub id: String,        // kaynak + ad; ör. "hkcu-run:OneDrive", "autostart:slack.desktop"
      pub name: String, pub command: String, pub source: StartupSource,
      pub enabled: bool, pub can_toggle: bool,
  }
  pub trait StartupBackend: Send + Sync {
      fn list(&self) -> Vec<StartupItem>;
      fn set(&self, item: &StartupItem, enabled: bool) -> Result<(), CoreError>; // denetimsiz yazar; denetim App'te
  }
  pub struct Autostart { pub user: PathBuf, pub system: Vec<PathBuf> }   // impl StartupBackend
  pub fn default_backend() -> Box<dyn StartupBackend> // Linux: ~/.config/autostart (XDG_CONFIG_HOME) + /etc/xdg/autostart; Windows: Task 3
  ```
  Okuma: `[Desktop Entry]` bölümünde `Name` (yoksa dosya adı), `Exec` (yoksa öğe atlanır). Kullanıcı dosyası aynı adlı sistem dosyasını örter; kaynağı yine de `SystemAutostart` değil `UserAutostart` olur.

- [ ] **Step 1: Testleri yaz** (geçici klasörlerle):
  - `lists_user_and_system`: kullanıcıda `a.desktop`, sistemde `b.desktop` ve `a.desktop` → iki öğe; `a` kullanıcınınki.
  - `hidden_and_gnome_flag_mean_disabled`: `Hidden=true` ve `X-GNOME-Autostart-enabled=false` dosyaları `enabled == false`.
  - `disabling_system_item_writes_user_copy`: sistem `b.desktop` kapatılır → kullanıcıda `b.desktop`, `Hidden=true` içerir; sistem dosyası baytı baytına aynı; liste `b`'yi kapalı ve `UserAutostart` gösterir.
  - `only_hidden_line_changes`: yorum, boş satır ve başka bölüm içeren kullanıcı dosyası kapatılıp açılır → son içerik, `Hidden=false` satırı dışında özgünle aynı sırada.
  - `enable_clears_gnome_flag`: `X-GNOME-Autostart-enabled=false` olan dosya açılır → `true`.
  - `invalid_files_are_skipped`: `[Desktop Entry]` veya `Exec` olmayan dosya listelenmez.
  - `symlink_is_not_touched` (`#[cfg(unix)]`): kullanıcı klasöründeki bağlantı `can_toggle == false`.
- [ ] **Step 2:** `cargo test -p zeyra-core --test startup_autostart` → derleme hatası.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4:** test → geçer.
- [ ] **Step 5: Commit:** `feat: autostart entries that can be turned off and on`

### Task 3: Windows başlangıç öğeleri

**Files:**
- Create: `crates/zeyra-core/src/startup/windows.rs`
- Test: `crates/zeyra-core/tests/startup_windows.rs` (`#![cfg(windows)]`)

**Interfaces:**
- Consumes: `StartupItem`, `StartupBackend`.
- Produces:
  ```rust
  pub struct WinStartup {
      pub user_base: String,            // HKCU altında; gerçekte r"Software\Microsoft\Windows\CurrentVersion"
      pub machine: bool,                // HKLM okunsun mu; testte false
      pub user_folder: PathBuf, pub common_folder: Option<PathBuf>,
  }
  ```
  Okunanlar: `{base}\Run` (→ onay `{base}\Explorer\StartupApproved\Run`), kullanıcı klasöründeki dosyalar (→ `...\StartupFolder`, değer adı dosya adı), `machine` ise HKLM `Run` ve `WOW6432Node\...\Run` (`Run32`) ile ortak klasör; bunlar `can_toggle = false`. Kimlikler: `hkcu-run:`, `hkcu-folder:`, `hklm-run:`, `hklm-run32:`, `common-folder:`. Klasör öğesinin `command`'ı dosya adıdır.

- [ ] **Step 1: Testleri yaz** (`Software\ZeyraTest-<uuid>` altında; `Drop` ile `remove_tree`; kullanıcının gerçek anahtarlarına dokunulmaz):
  - `run_values_are_listed_enabled`: Run'da `A = "C:\a.exe -x"` → `enabled`, `command == "C:\a.exe -x"`, `can_toggle`.
  - `approved_byte_decides`: onayda `A = [03, ...]` kapalı; `[06, ...]` açık; `[07, ...]` kapalı.
  - `toggle_writes_only_the_mark`: kapat → onay değeri 12 bayt, ilk bayt 3; Run değeri aynı; aç → `[2, 0 × 11]`; Run değeri yine aynı.
  - `folder_item_toggles`: kullanıcı klasöründe `B.lnk` → listelenir; kapatma `StartupFolder\B.lnk` yazar; dosya yerinde.
  - `machine_items_are_read_only`: `machine: true` ile listelenen HKLM öğesi (varsa) `can_toggle == false`; sahte `hklm-run:X` öğesiyle `set` → `NotAllowed`.
- [ ] **Step 2:** `cargo test -p zeyra-core --test startup_windows` → derleme hatası.
- [ ] **Step 3: Uygula;** `default_backend()` Windows'ta gerçek yolları verir (`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup`, `%PROGRAMDATA%\Microsoft\Windows\Start Menu\Programs\StartUp`).
- [ ] **Step 4:** test → geçer.
- [ ] **Step 5: Commit:** `feat: Windows startup items through the startup approval mark`

### Task 4: Uygulama katmanı ve komutlar

**Files:**
- Modify: `crates/zeyra-core/src/app.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/main.rs`, `ui/src/api.ts`, `ui/src/api.test.ts`
- Test: `crates/zeyra-core/tests/startup_app.rs`

**Interfaces:**
- Consumes: `StartupBackend`, `default_backend`, `Health`.
- Produces:
  - `App` alanı `startup: Box<dyn StartupBackend>` (`open` içinde `default_backend()`), `startup_listing: Mutex<Vec<StartupItem>>`; `App::with_startup(self, Box<dyn StartupBackend>) -> Self` (test için).
  - `App::startup_items(&self) -> Vec<StartupItem>` (listeyi saklar; ada göre sıralı).
  - `App::set_startup(&self, id: &str, enabled: bool) -> Result<StartupItem, CoreError>`: id son listede yoksa veya yeniden okunan öğe yoksa ya da `command`/`enabled` farklıysa `ItemChanged`; `!can_toggle` ise `NotAllowed`; sonra `set` ve yeniden okunan öğeyi döndürür.
  - Tauri: `health`, `open_task_manager`, `startup_items`, `set_startup(id, enabled)`; `api.health()`, `api.openTaskManager()`, `api.startupItems()`, `api.setStartup(id, enabled)`.

- [ ] **Step 1: Testleri yaz** (`Autostart` geçici klasörlerle):
  - `toggles_by_id`: listele, kapat → dönen öğe kapalı; yeniden listede de kapalı.
  - `unknown_id_is_rejected`: listelenmemiş kimlik → `ItemChanged`.
  - `changed_after_listing_is_rejected`: listeledikten sonra dosyanın `Exec`'i değişir → `ItemChanged`, dosya o haliyle kalır.
  - `read_only_item_is_rejected`: `can_toggle == false` öğe (bağlantı veya sahte arka uç) → `NotAllowed`.
  - `api.test.ts`: `setStartup("x", false)` → `invoke("set_startup", { id: "x", enabled: false })`.
- [ ] **Step 2:** testler → başarısız.
- [ ] **Step 3: Uygula;** bağlar `cargo test -p zeyra-core` ile üretilir.
- [ ] **Step 4:** `cargo test -p zeyra-core`, `pnpm --dir ui test`, `cargo clippy --workspace --all-targets -- -D warnings` → geçer.
- [ ] **Step 5: Commit:** `feat: computer health commands`

### Task 5: Bilgisayar Sağlığı ekranı

**Files:**
- Create: `ui/src/screens/Health.tsx`, `ui/src/screens/Health.test.tsx`, `ui/src/components/Switch.tsx`
- Modify: `ui/src/components/Sidebar.tsx` (`"health"`, Akıllı Bakım'ın altında, `Activity` ikonu), `ui/src/App.tsx`, `ui/src/i18n/tr.ts`, `ui/src/i18n/en.ts`, `ui/src/i18n/index.ts` (`itemChanged` hata metni), `ui/src/test-app.tsx`, `ui/src/theme.css`, `ui/src/components/controls.test.tsx`

**Interfaces:**
- Consumes: Task 4'ün `api` işlevleri.
- Produces: `Switch(props: { checked: boolean; disabled?: boolean; label: string; onChange: (v: boolean) => void })` — `role="switch"`, `aria-checked`, Boşluk ve Enter ile değişir.
- Ekran: üstte iki kutu (Bellek: "6,2 / 16,0 GB", oran çubuğu; İşlemci: "%23" veya ilk örnekte "—"); altta "Çok kaynak kullananlar" kutusu, Bellek/İşlemci bölümlü seçici (`.segments`), 8 satır, `taskManager` ise başlıkta "Görev Yöneticisi'nde aç"; en altta "Başlangıç öğeleri" kutusu: ad, komut (küçük yazı), kaynak ("Bu kullanıcı", "Bütün kullanıcılar"), sağda `Switch`. `canToggle` yanlışsa düğme kapalı ve satırda "Yönetici izni gerekir". Ölçüm ekran açıkken 2 sn'de bir; ekrandan çıkınca durur.
- Metin (tr): menü "Bilgisayar Sağlığı"; "Bellek", "İşlemci", "Çok kaynak kullananlar", "Başlangıç öğeleri", "Kapatılan öğe silinmez; istediğin zaman yeniden açabilirsin.", hata "Öğe değişmiş, liste yenilendi."

- [ ] **Step 1: Testleri yaz:**
  - `controls.test.tsx`: `Switch` Boşluk ile `onChange(false)`; `disabled` iken çağırmaz.
  - `shows_memory_and_processor`: `health` → "6,0 / 16,0 GB" ve "%25"; `cpu: null` → "—".
  - `lists_top_eight_and_sorts`: 10 program → 8 satır; "İşlemci" seçilince sıra işlemciye göre.
  - `polls_only_while_open` (sahte zamanlayıcı): ekranda 2 sn sonra ikinci `health`; başka ekrana geçince yeni çağrı yok.
  - `toggles_startup_item`: düğme → `setStartup(id, false)`; dönen öğeyle satır "kapalı".
  - `read_only_item`: `canToggle: false` → düğme kapalı, "Yönetici izni gerekir".
  - `changed_item_refreshes`: `setStartup` `{kind: "itemChanged"}` ile reddedilir → uyarı metni ve `startupItems` yeniden çağrılır.
- [ ] **Step 2:** `pnpm --dir ui test` → yeni testler başarısız.
- [ ] **Step 3: Uygula** (keyra-app `kit.tsx` `Toggle`'ının görünüşüne bak).
- [ ] **Step 4:** `pnpm --dir ui test`, `pnpm --dir ui exec tsc --noEmit` → geçer.
- [ ] **Step 5: Commit:** `feat: computer health screen`

### Task 6: Doğrulama

**Files:**
- Create: `docs/dogrulama/2026-12-saglik.md`, `docs/dogrulama/bilgisayar-sagligi.png`
- Modify: `docs/kararlar-ve-ertelenenler.md`

- [ ] **Step 1:** Uygulamayı çalıştır (dev sunucusu + `target/debug/zeyra.exe`, `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333`); ekranı aç, değerleri Görev Yöneticisi ile karşılaştır, ekran görüntüsü al. Gerçek başlangıç öğelerine dokunma.
- [ ] **Step 2:** Bağımsız denetim (en yetenekli model): Review Focus'taki beş madde ve "gerçek bir başlangıç öğesi silinebilir veya bozulabilir mi?".
- [ ] **Step 3:** Bulguları testle düzelt; ertelenenleri ve kararları belgeye yaz (zamanlanmış görevler ve systemd kullanıcı servisleri yok; geri alma Geçmiş'te değil aynı ekranda).
- [ ] **Step 4:** `cargo test --workspace`, `pnpm --dir ui test`; commit: `docs: verification of computer health`
