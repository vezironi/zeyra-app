# Zeyra Uygulamalar: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Kurulu uygulamaları listelemek, kendi kaldırıcısı veya paket yöneticisiyle kaldırmak, sonra kalıntılarını bulup çöpe taşınabilir göstermek; Akıllı Bakım'a kalıntıları eklemek.

**Architecture:** `apps/` modülü: ortak türler ve `AppSource` arka uçları (`windows.rs` kayıt defteri, `store.rs` WinRT `PackageManager`, `linux.rs` paket yöneticileri — komutlar bir `Runner` üzerinden çalışır ki ayrıştırma örnek çıktılarla test edilsin). `uninstall.rs` kaldırıcıyı kabuksuz başlatır ve bitişi kayıttan anlar. `leftovers.rs` aday klasörleri saf işlevle üretir; bulunanlar yeni `ScanSlot::Leftovers` taramasına kaydedilir ve silme yine `Engine::clean` ile yapılır. Kaldırılan uygulamalar `removed-apps.json`'da hatırlanır.

**Tech Stack:** Rust (`zeyra-core`, `windows` 0.62 WinRT, `windows-registry`), Tauri 2, React + TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-17-uygulamalar-design.md`; ana belge `docs/superpowers/specs/2026-12-16-zeyra-design.md` 5.1, 5.5, 6, 8.

## Global Constraints

- Kaldırma geri alınamaz; onay penceresi bunu açıkça söyler. Kaldırma geliştirme bilgisayarındaki gerçek uygulamalarda denenmez; testler kendi geçici kayıt anahtarlarını ve sahte uygulamayı kullanır.
- Hiçbir komut kabuktan geçmez. Windows: `std::os::windows::process::CommandExt::raw_arg`; MSI için `%SystemRoot%\System32\msiexec.exe /x {GUID}`. Store: WinRT `RemovePackageAsync`. Linux: `pkexec` + sabit program yolu + ayrı argümanlar.
- Zeyra yönetici olarak çalışmaz; izni kaldırıcı veya `pkexec` ister.
- Linux'ta önce kuru çalıştırma; listede temel paket varsa engel (apt: `Essential: yes` veya `Priority: required|important`; dnf: kernel, kernel-core, systemd, glibc, dnf, rpm, sudo, bash).
- Kalıntı: yalnızca tam ad/kimlik; ad 3 karakterden kısaysa veya ortak adsa (Microsoft, Google, Mozilla, Packages, Programs, Common Files, Temp, Cache) aranmaz; yayıncı klasörünün kendisi ve yönetici gerektiren yerler aranmaz. Kalıntılar `Category::Leftover`, `Safety::Review`, `Tool::Cleanup`, önceden seçilmez.
- Bitiş: kaldırıcı kapanınca kayıt okunur; duruyorsa 2 dk boyunca 2 sn'de bir; sonra "Hâlâ kurulu görünüyor" ve "Yeniden kontrol et".
- Commit mesajlarına ortak yazar satırı eklenmez.

## Review Focus

1. **Kaldırıcı kendini kopyalayıp hemen kapanıyor** (Inno Setup `unins000.exe`): Zeyra "kaldırıldı" demez, kayıt gidene kadar bekler. (Görev 4 testi)
2. **Kalıntı adı başka bir uygulamanın klasörüyle aynı** (ör. "Microsoft", yayıncı klasörü, kısa ad): önerilmez. (Görev 5 testi)
3. **UninstallString tırnaksız ve boşluklu yol** (`C:\Program Files\X\unins.exe /S`) veya `MsiExec.exe /I{GUID}` (kurulum!): doğru program çalışır; MSI her zaman `/x` ile. (Görev 4 testi)
4. **Kullanıcı kaldırıcıda "İptal"e bastı:** uygulama listede kalır, kalıntı aranmaz. (Görev 4 testi)
5. **apt kuru çalıştırması başka paketleri de siliyor veya temel paket içeriyor:** liste önce gösterilir; temel pakette düğme kapalı, çekirdek de reddeder. (Görev 3 testi)

---

### Task 1: Uygulama türleri ve Windows kaldırma kayıtları

**Files:**
- Create: `crates/zeyra-core/src/apps/mod.rs`, `crates/zeyra-core/src/apps/windows.rs`
- Modify: `crates/zeyra-core/src/lib.rs`
- Test: `crates/zeyra-core/tests/apps_windows.rs` (`#![cfg(windows)]`, `HKCU\Software\ZeyraTest-<uuid>` altında)

**Interfaces:**
- Produces:
  ```rust
  #[derive(Serialize, TS)] pub enum AppKind { Desktop, Store, Apt, Dnf, Flatpak, Snap }
  #[derive(Clone, Serialize, TS)] pub struct AppEntry {
      pub id: String,                 // "hkcu:{anahtar}", "hklm:{anahtar}", "hklm32:{anahtar}", "store:{aile}", "apt:{paket}", ...
      pub name: String, pub publisher: String,
      #[ts(type = "number | null")] pub bytes: Option<u64>,
      pub installed: Option<String>,  // "YYYY-MM-DD"
      pub kind: AppKind,
  }
  /// Kaldırma ve kalıntı için gereken, arayüze gitmeyen bilgi.
  #[derive(Clone)] pub struct AppRecord { pub entry: AppEntry, pub uninstall: Uninstall, pub install_location: Option<PathBuf>, pub family: Option<String> }
  #[derive(Clone)] pub enum Uninstall { Command(String), Msi(String /* {GUID} */), Store(String /* tam paket adı */), Package(Vec<String> /* paket adları */) }
  pub trait AppSource: Send + Sync { fn list(&self) -> Vec<AppRecord>; }
  pub struct RegistryApps { pub roots: Vec<(RegRoot, String)> } // gerçekte üç Uninstall anahtarı; testte geçici anahtar
  pub enum RegRoot { CurrentUser, LocalMachine }
  ```
  Gizlenenler: `SystemComponent=1`, `ParentKeyName` var, `ReleaseType` ∈ {Update, Hotfix, Security Update}, `DisplayName` veya `UninstallString` yok. `WindowsInstaller=1` ve anahtar adı `{GUID}` ise `Uninstall::Msi`. Boyut `EstimatedSize` (KB) × 1024. Tarih `InstallDate` (`yyyymmdd`) → `YYYY-MM-DD`, geçersizse `None`.

- [ ] **Step 1: Testleri yaz:** `lists_visible_entries` (ad, yayıncı, boyut, tarih); `hides_components_updates_and_broken` (dört gizleme kuralının her biri); `msi_entry_uses_product_code` (`{12345678-...}` anahtarı, `UninstallString = "MsiExec.exe /I{...}"` → `Uninstall::Msi("{...}")`); `bad_date_is_none`.
- [ ] **Step 2:** `cargo test -p zeyra-core --test apps_windows` → derleme hatası.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4:** test → geçer.
- [ ] **Step 5: Commit:** `feat: installed programs from the uninstall registry`

### Task 2: Microsoft Store uygulamaları

**Files:**
- Create: `crates/zeyra-core/src/apps/store.rs`
- Modify: `crates/zeyra-core/Cargo.toml` (`windows` özellikleri: `Foundation`, `Foundation_Collections`, `Management_Deployment`, `ApplicationModel`, `Storage`)
- Test: `crates/zeyra-core/tests/apps_store.rs` (`#![cfg(windows)]`)

**Interfaces:**
- Produces: `pub struct StoreApps;` (`impl AppSource`, `PackageManager::FindPackagesForUser("")`); `pub fn visible(is_framework: bool, is_resource: bool, signature_system: bool, non_removable: bool) -> bool` (hepsi yanlışsa görünür); `pub(crate) fn remove_store(full_name: &str) -> Result<(), CoreError>` (`RemovePackageAsync(..).get()`). Kimlik `store:{PackageFamilyName}`, ad `DisplayName`, yayıncı `PublisherDisplayName`, kurulum yeri `InstalledLocation`, aile adı `family`.
- [ ] **Step 1: Testleri yaz:** `visibility_rules` (her bayrak tek başına gizler); `real_store_list_reads` (liste okunur, hiçbir öğe çatı paketi değil, kimlikler `store:` ile başlar; liste boş olabilir).
- [ ] **Step 2:** test → derleme hatası.
- [ ] **Step 3: Uygula.** `NonRemovable` WinRT'de yoksa `SignatureKind::System` ile birlikte değerlendir; seçimi ledger'a yaz.
- [ ] **Step 4:** test → geçer.
- [ ] **Step 5: Commit:** `feat: removable Microsoft Store apps`

### Task 3: Linux paketleri ve kaldırma planı

**Files:**
- Create: `crates/zeyra-core/src/apps/linux.rs`
- Test: `crates/zeyra-core/tests/apps_linux.rs` (her sistemde; komut çıktıları örnek metin)

**Interfaces:**
- Produces:
  ```rust
  pub trait Runner: Send + Sync { fn run(&self, program: &str, args: &[&str]) -> Option<String>; } // stdout; başarısızsa None
  pub struct LinuxApps { pub runner: Box<dyn Runner>, pub desktop_dirs: Vec<PathBuf> }   // impl AppSource
  #[derive(Serialize, TS)] pub struct RemovalPlan { pub removes: Vec<String>, pub blocked_by: Option<String> }
  pub fn plan_removal(runner: &dyn Runner, app: &AppRecord) -> Result<RemovalPlan, CoreError>
  pub fn removal_command(app: &AppRecord) -> Option<(String, Vec<String>)> // program, argümanlar
  pub fn parse_dpkg_search(out: &str) -> Vec<(String, PathBuf)>      // "paket: /yol"
  pub fn parse_apt_simulate(out: &str) -> Vec<String>                 // "Remv paket [sürüm]"
  pub fn parse_dnf_assumeno(out: &str) -> Vec<String>                 // "Removing:" bölümü
  pub fn parse_flatpak_list(out: &str) -> Vec<(String, String, String)> // kimlik, ad, kurulum (user|system)
  pub fn parse_snap_list(out: &str) -> Vec<String>
  ```
  Listeleme: masaüstü dosyaları → `dpkg -S` (yoksa `rpm -qf --qf '%{NAME}\n'`); ad masaüstü dosyasının `Name`'i; `NoDisplay=true` olanlar atlanır. apt temel paket denetimi: `dpkg-query -W -f '${Package} ${Essential} ${Priority}\n' <paketler>`. Komutlar: apt `pkexec /usr/bin/apt-get remove -y <paket>`; dnf `pkexec /usr/bin/dnf remove -y <paket>`; flatpak `/usr/bin/flatpak uninstall -y --user|--system <kimlik>`; snap `pkexec /usr/bin/snap remove <ad>`.

- [ ] **Step 1: Testleri yaz:** her ayrıştırıcı için gerçekçi örnek çıktı; `apt_plan_lists_extra_packages` (sahte runner: `Remv a`, `Remv b` → `removes == [a, b]`); `essential_blocks` (`dpkg-query` "b yes optional" → `blocked_by == Some("b")`; "c no required" de engeller); `dnf_protected_blocks` (`systemd` listede → engel); `commands_have_no_shell` (hiçbir komut `sh`, `bash`, `-c` içermez; paket adı tek argüman).
- [ ] **Step 2:** test → derleme hatası.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4:** test → geçer.
- [ ] **Step 5: Commit:** `feat: Linux packages with a dry run before removal`

### Task 4: Kaldırma ve bitişi anlama

**Files:**
- Create: `crates/zeyra-core/src/apps/uninstall.rs`
- Modify: `crates/zeyra-core/src/app.rs` (alanlar: `apps: Vec<Box<dyn AppSource>>`, `app_listing: Mutex<Vec<AppRecord>>`), `crates/zeyra-core/src/error.rs` (`Blocked(String)` — temel paket)
- Test: `crates/zeyra-core/tests/apps_uninstall.rs`

**Interfaces:**
- Consumes: Task 1-3 türleri.
- Produces:
  ```rust
  pub fn split_command(s: &str) -> Option<(PathBuf, String)> // program, ham argümanlar
  impl App {
      pub fn with_apps(self, sources: Vec<Box<dyn AppSource>>) -> Self;
      pub fn apps(&self) -> Vec<AppEntry>;                         // listeyi saklar, ada göre
      pub fn removal_plan(&self, id: &str) -> Result<RemovalPlan, CoreError>; // Windows'ta removes == [ad], blocked_by None
      /// Kaldırıcıyı başlatır ve kapanmasını bekler (uzun sürebilir; komut async).
      pub fn uninstall(&self, id: &str) -> Result<(), CoreError>;
      /// Kayıt hâlâ duruyor mu; gittiyse uygulamayı `removed-apps.json`'a ekler.
      pub fn still_installed(&self, id: &str) -> bool;
  }
  ```
  `split_command`: tırnakla başlıyorsa tırnak içi program; değilse büyük/küçük harf fark etmeden ilk `.exe`'ye kadar (dahil) program; kalan ham argüman. Program göreliyse `None`. `Uninstall::Msi` için `split_command` kullanılmaz. `uninstall`: id son listede yoksa `ItemChanged`; `removal_plan.blocked_by` varsa `Blocked`.
- [ ] **Step 1: Testleri yaz:**
  - `split_command_cases`: `"C:\A B\u.exe" /S` → (`C:\A B\u.exe`, `/S`); `C:\Program Files\X\unins000.exe /SILENT` → (`C:\Program Files\X\unins000.exe`, `/SILENT`); `rundll32.exe x` → `None` (göreli); boş → `None`.
  - `msi_always_removes`: `MsiExec.exe /I{G}` kaydı → çalışan komut `msiexec.exe /x {G}` (sahte başlatıcıyla gözlenir).
  - `windows_fake_app_roundtrip` (`#[cfg(windows)]`): geçici HKCU anahtarına sahte uygulama: kaldırıcısı `cmd.exe /c` değil, test sırasında derlenmiş küçük bir `.exe` yerine `%SystemRoot%\System32\reg.exe delete <anahtar> /f` — kaldırma sonrası `still_installed == false`, `removed-apps.json`'da kayıt var.
  - `cancelled_uninstaller_keeps_app`: kaldırıcı `reg.exe query <anahtar>` (bir şey silmez) → `still_installed == true`, `removed-apps.json`'da kayıt yok.
  - `blocked_plan_is_refused` (sahte `AppSource` + sahte runner) → `Err(Blocked("b"))`, hiçbir komut çalışmaz.
- [ ] **Step 2:** test → başarısız.
- [ ] **Step 3: Uygula.** Bekleme ve 2 sn aralıklı yoklama arayüzde (`still_installed`'ı çağırarak); çekirdek yalnızca tek seferlik denetim verir.
- [ ] **Step 4:** test → geçer.
- [ ] **Step 5: Commit:** `feat: run uninstallers without a shell and see whether the app is gone`

### Task 5: Kalıntılar ve Akıllı Bakım

**Files:**
- Create: `crates/zeyra-core/src/apps/leftovers.rs`
- Modify: `crates/zeyra-core/src/model.rs` (`Category::Leftover`), `crates/zeyra-core/src/engine.rs` (`ScanSlot::Leftovers`), `crates/zeyra-core/src/care.rs` (`CareSummary.leftovers: Option<Amount>`; `review` ve `freeable_bytes`'a katılır), `ui/src/i18n/{tr,en}.ts` (kategori adı)
- Test: `crates/zeyra-core/tests/apps_leftovers.rs`

**Interfaces:**
- Produces:
  ```rust
  #[derive(Serialize, Deserialize, Clone)] pub struct Removed { pub name: String, pub publisher: String, pub id: String, pub family: Option<String>, pub install_location: Option<PathBuf>, pub removed_at: i64 }
  pub struct LeftoverDirs { pub roots: Vec<PathBuf> /* AppData\Roaming, AppData\Local, Local\Programs | ~/.config, ~/.local/share, ~/.cache */, pub packages: Option<PathBuf>, pub flatpak: Option<PathBuf>, pub snap: Option<PathBuf>, pub home: PathBuf }
  pub fn candidates(app: &Removed, dirs: &LeftoverDirs) -> Vec<PathBuf> // yalnızca var olan klasörler
  impl App {
      pub fn leftovers(&self) -> Leftovers;   // hatırlananların hepsi; ScanSlot::Leftovers'a kaydeder
  }
  #[derive(Serialize, TS)] pub struct Leftovers { pub scan_id: ScanId, pub items: Vec<ItemView> }
  ```
  `candidates`: kökler × {ad, yayıncı\ad, kimliğin paket adı kısmı}; büyük/küçük harf fark etmeden tam eşleşme (Windows), birebir (Linux); kurallar Global Constraints'teki gibi; `install_location` yalnızca hâlâ varsa ve `home` içindeyse. Bulunan her yol `Checker::check(.., Tool::Cleanup)`'tan geçmezse atlanır. Akıllı Bakım `care_summary` `Leftovers` yuvasındaki taramayı okur; `useCare.start()` `api.leftovers()` çağırır.
- [ ] **Step 1: Testleri yaz:** `finds_name_and_publisher_folders` (Roaming\Ad ve Local\Yayıncı\Ad bulunur, Local\Yayıncı bulunmaz); `case_insensitive_on_windows` (`#[cfg(windows)]`); `skips_short_and_common_names` ("Go", "Microsoft" → boş); `install_location_outside_home_skipped`; `store_packages_folder` (`Packages\{aile}`); `leftovers_are_review_and_undoable` (sahte `Removed` + klasör → `leftovers()` İncele, seçilmemiş; `clean` taşır, `restore` geri getirir); `care_counts_leftovers` (`care_summary().leftovers == Some(..)`, `freeable_bytes` içerir).
- [ ] **Step 2:** test → başarısız.
- [ ] **Step 3: Uygula.**
- [ ] **Step 4:** `cargo test -p zeyra-core` → geçer.
- [ ] **Step 5: Commit:** `feat: leftovers of apps removed with Zeyra`

### Task 6: Komutlar

**Files:**
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/main.rs`, `ui/src/api.ts`, `ui/src/api.test.ts`

**Interfaces:**
- Produces: Tauri `apps`, `removal_plan(id)`, `uninstall(id)` (async, kaldırıcı kapanınca döner), `still_installed(id)`, `leftovers`; `api.apps()`, `api.removalPlan(id)`, `api.uninstall(id)`, `api.stillInstalled(id)`, `api.leftovers()`.
- [ ] **Step 1:** `api.test.ts`: `uninstall("x")` → `invoke("uninstall", { id: "x" })`.
- [ ] **Step 2:** → başarısız. **Step 3:** uygula. **Step 4:** `pnpm --dir ui test`, `cargo clippy --workspace --all-targets -- -D warnings` → geçer.
- [ ] **Step 5: Commit:** `feat: apps commands`

### Task 7: Uygulamalar ekranı

**Files:**
- Create: `ui/src/screens/Apps.tsx`, `ui/src/screens/Apps.test.tsx`
- Modify: `ui/src/components/Sidebar.tsx` (`"apps"`, Bilgisayar Sağlığı'nın altında, `LayoutGrid` ikonu), `ui/src/App.tsx`, `ui/src/i18n/{tr,en}.ts`, `ui/src/i18n/index.ts` (`blocked` hatası), `ui/src/test-app.tsx`, `ui/src/useCare.ts`, `ui/src/screens/Overview.tsx` (kalıntı satırı), `ui/src/theme.css`

**Interfaces:**
- Ekran: arama kutusu, Ad/Boyut sıralaması (`.segments`), satırlar (ad, yayıncı · tarih, boyut, "Kaldır"). Kaldır → `removalPlan` → onay penceresi: başlık "{ad} kaldırılsın mı?", metin "Bu işlem geri alınamaz. Kaldırma {kaldırıcı/paket yöneticisi} ile yapılır."; Linux'ta `removes` listesi; `blockedBy` varsa düğme kapalı ve "{paket} sistemin temel parçası; kaldırılamaz." Onay → durum "Kaldırıcı açık" → `uninstall` döner → `stillInstalled` 2 sn'de bir, en çok 60 kez → gittiyse "Kaldırıldı" + kalıntılar (`leftovers` içinden bu uygulamanınkiler) seçilebilir liste + "Çöpe taşı" (mevcut `useMoving`); kalmışsa "Hâlâ kurulu görünüyor" + "Yeniden kontrol et".
- Akıllı Bakım: kalıntı varsa satır "Kaldırılan uygulamaların kalıntıları", tıklayınca Uygulamalar ekranı.
- [ ] **Step 1: Testleri yaz:** `lists_and_searches`; `sorts_by_size` (boyutsuz olanlar sonda); `confirm_says_irreversible`; `linux_plan_lists_packages`; `blocked_plan_disables_button`; `waits_until_gone_then_shows_leftovers` (`stillInstalled` önce `true` sonra `false`; kalıntı hiçbiri seçili değil); `still_installed_after_timeout_offers_recheck` (sahte zamanlayıcı ile 60 deneme); `care_shows_leftovers_row`.
- [ ] **Step 2:** → başarısız. **Step 3:** uygula. **Step 4:** `pnpm --dir ui test`, `tsc --noEmit` → geçer.
- [ ] **Step 5: Commit:** `feat: apps screen with uninstall and leftovers`

### Task 8: Doğrulama

**Files:**
- Create: `docs/dogrulama/2026-12-uygulamalar.md`, `docs/dogrulama/uygulamalar.png`
- Modify: `docs/kararlar-ve-ertelenenler.md`

- [ ] **Step 1:** Gerçek listeyi oku (`apps()`), Ayarlar > Uygulamalar ile sayıyı ve birkaç boyutu karşılaştır; hiçbir şey kaldırma.
- [ ] **Step 2:** Sahte uygulamayla uçtan uca: `HKCU\...\Uninstall\ZeyraDeneme` + `%LOCALAPPDATA%\ZeyraDeneme` kalıntısı + kaldırıcı olarak `reg.exe delete`; uygulamada kaldır, kalıntıyı çöpe taşı, geri al; sonunda anahtarı ve klasörü sil. Ekran görüntüsü.
- [ ] **Step 3:** Bağımsız denetim (en yetenekli model): Review Focus ve "kaldırma yanlış programı çalıştırabilir veya yanlış klasörü kalıntı diye önerebilir mi?".
- [ ] **Step 4:** Bulguları testle düzelt; kararları ve ertelenenleri yaz; `cargo test --workspace`, `pnpm --dir ui test`; commit `docs: verification of the apps package`.
