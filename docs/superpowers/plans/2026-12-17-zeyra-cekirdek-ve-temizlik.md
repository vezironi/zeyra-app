# Zeyra Çekirdek ve Temizlik: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Temizlik kategorilerini tarayan, seçilenleri sistem çöpüne taşıyan ve geri alabilen, Windows ve Linux'ta uçtan uca çalışan ilk Zeyra sürümü.

**Architecture:** Tauri'den bağımsız `zeyra-core` bütün güvenlik kurallarını uygular ve silmenin tek kapısıdır (`Engine`). `src-tauri` ince bir kabuktur; arayüz yalnızca tarama ve öğe kimliği gönderir. Sistem çöpü ve sistem bilgisi trait arkasındadır, böylece kurallar sahte çöple test edilir.

**Tech Stack:** Rust 1.100, Tauri 2.13, React + TypeScript + Vite, pnpm. Çekirdek: `trash` 5.4, `rusqlite` (bundled), `sysinfo`, `windows`, `thiserror`, `serde`, `uuid`, `ts-rs`, `dunce`; testte `tempfile`. Arayüz testi: Vitest + Testing Library.

**Spec:** `docs/superpowers/specs/2026-12-16-zeyra-design.md`

**Kapsam:** Tasarımın 9. bölümündeki 1. ve 2. adım. Disk Haritası, Büyük Dosyalar, Kopyalar (plan 2), Uygulamalar (plan 3), Akıllı Tarama ve paketler (plan 4) ayrı planlardır. Menüde yalnızca çalışan ekranlar görünür.

## Global Constraints

- Tasarımın 6. bölümündeki 11 kural bağlayıcıdır ve çekirdekte uygulanır.
- Kendiliğinden kalıcı silme yoktur. Üretim kodunda `fs::remove_*` yasaktır; kalıcı silme yalnızca `SystemTrash::purge` ve Görev 9'daki paket komutudur.
- Uygulama internete bağlanmaz: ağ kütüphanesi, uzak yazı tipi ve uzak kaynak yok.
- Uygulama yönetici olarak çalışmaz.
- Sistemler: Windows 10 22H2 ve 11; Ubuntu 22.04+, Debian 12+, güncel Fedora; hepsi x64.
- Testler yalnızca `tempfile` ile oluşturdukları dosyaları siler; gerçek çöpten yalnızca kendi koydukları öğeyi kaldırır.
- Arayüz metinleri `tr` ve `en` sözlüklerindedir. Korkutucu dil yok; boyutlar diskte kaplanan alandır.
- Slane'in adı, logosu, metni ve görseli kullanılmaz.
- Bu ağda cargo için `CARGO_HTTP_MULTIPLEXING=false` gerekir (HTTP/2 hataları görüldü).

## Review Focus

1. **Seçilen klasörün içinde hariç tutulan klasör var** (`proje/node_modules/ozel`): üst klasör de silinmez. → Görev 2
2. **Uygulama taşıma sırasında kapanır:** açılışta öğenin durumu çöpe bakılarak düzeltilir, Geri al çalışır. → Görev 6
3. **Aynı yol iki kez silinir:** Geri al, o işlemin öğesini getirir, eskisini değil. → Görev 6
4. **Türkçe, boşluklu veya Linux'ta UTF-8 olmayan ad:** geçmişe bozulmadan yazılır ve geri yüklenir. → Görev 3
5. **Onay sırasında düğmeye iki kez basılır veya eski tarama kullanılır:** ikinci istek hiçbir şey silmez. → Görev 5

## Dosya yapısı

```
Cargo.toml                         workspace
.github/workflows/ci.yml           Windows + Ubuntu testleri
crates/zeyra-core/src/
  lib.rs  model.rs  error.rs       ortak türler
  safety.rs                        korunan yollar, parmak izi
  history.rs                       SQLite geçmişi
  trash.rs                         TrashBackend, SystemTrash, FakeTrash
  engine.rs                        temizleme, geri alma, kalıcı silme
  scan.rs                          gezme, boyut, iptal
  rules/{mod,temp,browser,packages,dev,crash,thumbs,syspkg}.rs
  settings.rs                      JSON ayarlar
  platform/{mod,windows,linux}.rs  sisteme özel kod
src-tauri/src/{main,commands,state}.rs
ui/src/{App.tsx, api.ts, i18n/{tr,en}.ts, screens/, components/, bindings/}
```

## Ön koşul

Linux doğrulaması için WSL Ubuntu'da Rust, Node ve derleme paketleri kurulu değil; `sudo` kullanıcının parolasını ister. Kullanıcı şunu bir kez çalıştırır:
`sudo apt update && sudo apt install -y build-essential curl libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev nodejs npm`
Rust, `rustup` ile kullanıcı hesabına kurulur. Windows görevleri bunu beklemez.

---

### Task 1: Workspace ve ortak türler

**Files:** Create: `Cargo.toml`, `.gitignore`, `crates/zeyra-core/{Cargo.toml,src/lib.rs,src/model.rs,src/error.rs}`, `.github/workflows/ci.yml`

**Interfaces — Produces** (`model.rs`; hepsi `Serialize`, arayüze gidenler ayrıca `ts_rs::TS`):

```rust
pub type ItemId = String;   // uuid v4
pub type ScanId = String;
pub type OpId = i64;
pub enum Category { Temp, Thumbnails, BrowserCache, PackageCache, CrashReports, ProjectArtifacts, SystemPackageCache }
pub enum Safety { Safe, Review }
pub enum ItemKind { File, Dir }
pub struct Fingerprint { pub kind: ItemKind, pub bytes: u64, pub files: u64, pub newest_mtime_ns: i128 }
pub struct ScanItem { pub id: ItemId, pub category: Category, pub safety: Safety, pub label: String,
    pub path: PathBuf, pub fingerprint: Fingerprint, pub blocked_by: Option<String>, pub reversible: bool }
pub struct ItemView { /* ScanItem'ın arayüz hali: path yerine display_path: String, bytes: u64 */ }
pub enum Outcome { Trashed, Skipped(Reason), Failed(Reason) }
pub enum Reason { Protected, Changed, Missing, InUse, PermissionDenied, TrashUnavailable, UnknownItem, Blocked, Other(String) }
pub struct ItemResult { pub item_id: ItemId, pub display_path: String, pub bytes: u64, pub outcome: Outcome }
```

`error.rs`: `CoreError { ScanExpired, QuotaExceeded { volume: String, needed: u64, free: u64 }, Cancelled, Db(String), Io(String) }`.

- [ ] **Step 1:** `git init -b main`; `.gitignore`: `target/`, `node_modules/`, `dist/`. Tasarım ve planı commit et.
- [ ] **Step 2:** Workspace'i ve türleri yaz. Test `safe_is_only_preselected`: `Safety::Safe.preselected() == true`, `Safety::Review.preselected() == false`.
- [ ] **Step 3:** CI: `windows-latest` ve `ubuntu-22.04` üzerinde `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`. (Uzak depo açılana kadar çalışmaz; yerelde aynı komutlar koşulur.)
- [ ] **Step 4:** Run: `cargo test -p zeyra-core` → 1 passed. Commit: `feat: workspace and core model`

### Task 2: Güvenlik denetimi

**Files:** Create: `safety.rs`, `platform/{mod,windows,linux}.rs`; Test: `crates/zeyra-core/tests/safety.rs`

**Interfaces — Produces:**

```rust
pub enum Tool { Cleanup, Browse }              // Browse: sonraki planların araçları
pub struct SafetyPolicy { pub system: Vec<PathBuf>, pub home: PathBuf, pub app_data: Vec<PathBuf>,
    pub user_roots: Vec<PathBuf>, pub excluded: Vec<PathBuf> }
impl SafetyPolicy {
    pub fn for_current_user(excluded: Vec<PathBuf>) -> Self;
    pub fn check(&self, path: &Path, tool: Tool) -> Result<(), Reason>;   // Err(Protected | Missing)
}
pub fn fingerprint(path: &Path) -> std::io::Result<Fingerprint>;          // bağlantı izlemez
pub fn revalidate(item: &ScanItem, policy: &SafetyPolicy) -> Result<(), Reason>;
// platform
pub fn is_link(meta: &Metadata) -> bool;       // symlink + Windows reparse point
pub fn is_cloud_only(meta: &Metadata) -> bool; // RECALL_ON_DATA_ACCESS | OFFLINE; Linux: false
pub fn disk_usage(path: &Path, meta: &Metadata) -> u64;
```

`check` sırası: yol mutlak değilse veya `..` içeriyorsa reddet; yolun kendisi bağlantıysa reddet; **üst klasörü** canonicalize et (`dunce`), adı ekle; sonra karşılaştır. Windows'ta karşılaştırma büyük/küçük harfe duyarsız. Kurallar:
- `system` ve `excluded`: yolun kendisi, içi **ve onları içeren üst klasörler** yasak.
- `home`, `user_roots` (Belgeler, Resimler, Masaüstü, İndirilenler, Müzik, Videolar): kendisi ve üstü yasak, içi serbest.
- `app_data` (`AppData`, `~/.config`, `~/.local`, `~/.ssh`, `~/.gnupg`): `Browse` için içi de yasak; `Cleanup` için yalnızca kendisi ve üstü yasak.
- Bütün disk kökleri yasak. Linux `system`: `/usr /etc /boot /bin /sbin /lib /lib64 /opt /var /root /proc /sys /dev /run`. Windows: `%SystemRoot%`, iki Program Files, `%ProgramData%`.

- [ ] **Step 1:** Başarısız testler (politika geçici klasörlerle kurulur):

```rust
assert_eq!(p.check(&system.join("x.dll"), Tool::Cleanup), Err(Reason::Protected));      // protects_system
assert_eq!(p.check(&home, Tool::Cleanup), Err(Reason::Protected));                       // protects_home_itself
assert_eq!(p.check(&home.join("Documents"), Tool::Browse), Err(Reason::Protected));      // protects_user_root
assert_eq!(p.check(&home.join("Documents/a.zip"), Tool::Browse), Ok(()));                // allows_inside_user_root
assert_eq!(p.check(&appdata.join("App/settings"), Tool::Browse), Err(Reason::Protected));
assert_eq!(p.check(&appdata.join("App/Cache"), Tool::Cleanup), Ok(()));
assert_eq!(p.check(&excluded.parent().unwrap(), Tool::Cleanup), Err(Reason::Protected)); // excluded_descendant_blocks_parent
assert_eq!(p.check(&home.join("a/../../sys"), Tool::Cleanup), Err(Reason::Protected));   // rejects_dotdot
assert_eq!(p.check(&link_to_system, Tool::Cleanup), Err(Reason::Protected));             // rejects_link
assert_eq!(p.check(&link_to_system.join("x"), Tool::Cleanup), Err(Reason::Protected));   // link_in_parent_resolved
#[cfg(windows)] assert_eq!(p.check(&upper(&system), Tool::Cleanup), Err(Reason::Protected));
```

Ayrıca: `fingerprint_does_not_follow_links` (bağlantı hedefindeki 1 MB sayılmaz); `revalidate_detects_change` (içine dosya eklenen klasör → `Changed`; silinen → `Missing`). Bağlantı testleri Windows'ta `cmd /C mklink /J` ile junction kullanır.
- [ ] **Step 2:** Run: `cargo test -p zeyra-core --test safety` → FAIL (derlenmez).
- [ ] **Step 3:** Uygula. Windows `disk_usage`: `GetCompressedFileSizeW`; Linux: `blocks() * 512`. Aynı hard link bir taramada bir kez sayılır.
- [ ] **Step 4:** Aynı komut → PASS. Commit: `feat: path safety policy`

### Task 3: Geçmiş veritabanı

**Files:** Create: `history.rs`; Test: aynı dosyada

**Interfaces — Produces:**

```rust
pub enum RecordState { Pending, Trashed, Skipped, Failed, Restored, Purged, Gone }
pub struct Record { pub id: i64, pub op: OpId, pub path: PathBuf, pub bytes: u64, pub category: Category,
    pub state: RecordState, pub trash_id: Option<OsString>, pub reason: Option<String> }
pub struct Operation { pub id: OpId, pub started_at: i64, pub finished_at: Option<i64>, pub records: Vec<Record> }
impl History {
    pub fn open(path: &Path) -> Result<Self, CoreError>;
    pub fn begin(&mut self, items: &[ScanItem]) -> Result<Operation, CoreError>;  // hepsi Pending, tek transaction
    pub fn set_state(&mut self, record: i64, s: RecordState, trash_id: Option<&OsStr>, reason: Option<&str>) -> Result<(), CoreError>;
    pub fn finish(&mut self, op: OpId) -> Result<(), CoreError>;
    pub fn get(&self, op: OpId) -> Result<Option<Operation>, CoreError>;
    pub fn list(&self, limit: u32) -> Result<Vec<Operation>, CoreError>;          // yeniden eskiye
    pub fn pending(&self) -> Result<Vec<(OpId, i64 /*started_at*/, Record)>, CoreError>;
}
```

Yollar ve `trash_id` BLOB saklanır: Unix'te ham bayt, Windows'ta UTF-16LE. Şema sürümü `PRAGMA user_version = 1`; WAL açık.

- [ ] **Step 1:** Başarısız testler: `pending_survives_reopen` (begin → kapat → aç → `pending().len() == 2`); `roundtrips_names` (`"Çöp ğüşı İ.txt"`, Linux'ta ayrıca `OsStr::from_bytes(b"a\xff")`); `list_is_newest_first`.
- [ ] **Step 2:** Run: `cargo test -p zeyra-core history` → FAIL; uygula; → PASS. Commit: `feat: operation history`

### Task 4: Çöp arka ucu ve kota

**Files:** Create: `trash.rs`; Modify: `platform/*.rs`; Test: `tests/real_trash.rs`

**Interfaces — Produces:**

```rust
pub struct TrashEntry { pub id: OsString, pub original_path: PathBuf, pub deleted_at: i64 }
pub struct VolumeQuota { pub volume: String, pub free: u64, pub enabled: bool }
pub trait TrashBackend: Send + Sync {
    fn put(&self, path: &Path) -> Result<(), Reason>;
    fn list(&self) -> Result<Vec<TrashEntry>, Reason>;
    fn restore(&self, id: &OsStr) -> Result<(), RestoreError>;   // Collision(PathBuf) | Gone | Other(String)
    fn purge(&self, id: &OsStr) -> Result<(), Reason>;
    fn quota(&self, path: &Path) -> Option<VolumeQuota>;         // Linux: None
}
pub struct SystemTrash;
pub struct FakeTrash;  // `test-util` özelliği: geçici klasöre taşır; kota, hata ve "put sonrası çök" ayarlanabilir
```

`SystemTrash`, `trash::delete` ve `trash::os_limited::{list, restore_all, purge_all}` kullanır. Bu sürüm Windows'ta `RecycleItem` çağırır ve sığmayan öğede hata döndürür; yine de kutu dolunca **eski** öğeler silinebildiği için kota ayrıca denetlenir. COM yüzünden bütün çağrılar tek bir iş parçacığında yapılır.

Windows kotası: `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{GUID}` altındaki `MaxCapacity` (MB) ve `NukeOnDelete`; kullanılan alan `SHQueryRecycleBinW`. Kayıt yoksa kapasite birim boyutunun %5'i sayılır. `NukeOnDelete=1` → `enabled: false`. Linux'ta ev klasöründen farklı birimde çöp klasörü yoksa `put` büyük veriyi ev birimine kopyalayabilir; farklı birim ve `.Trash`/`.Trash-$uid` oluşturulamıyorsa `TrashUnavailable` döner.

- [ ] **Step 1:** `tests/real_trash.rs`, başarısız: `put_restore_roundtrip` (benzersiz adlı geçici dosya; put → yok; list içinde bulunur; restore → içerik aynı); `restore_never_overwrites` (aynı yola yeni dosya yazılır → `Collision`, yeni dosyanın içeriği değişmez); `purge_removes_only_own` (iki öğe, biri purge → diğeri listede; sonunda o da kaldırılır).
- [ ] **Step 2:** Run: `cargo test -p zeyra-core --test real_trash -- --test-threads=1` → FAIL; uygula; → PASS.
- [ ] **Step 3:** Birim testi `parses_quota`: kapasite 1000 MB, kullanılan 400 MB → `free == 600 * 1024 * 1024`; kullanılan kapasiteden büyükse `free == 0`. Commit: `feat: system trash backend`

### Task 5: Temizleme motoru

**Files:** Create: `engine.rs`; Test: `tests/engine_clean.rs`

**Interfaces — Consumes:** Görev 2-4. **Produces:**

```rust
pub struct Engine { /* policy, Box<dyn TrashBackend>, History, taramalar */ }
impl Engine {
    pub fn new(policy: SafetyPolicy, trash: Box<dyn TrashBackend>, history: History) -> Self;
    pub fn register_scan(&mut self, items: Vec<ScanItem>) -> ScanId;   // önceki taramayı geçersiz kılar
    pub fn clean(&mut self, scan: &str, ids: &[ItemId], progress: &mut dyn FnMut(usize, usize)) -> Result<CleanReport, CoreError>;
}
pub struct CleanReport { pub op: OpId, pub trashed_bytes: u64, pub results: Vec<ItemResult> }
```

`clean` sırası: taramayı **tüket** (ikinci çağrı `ScanExpired`) → kimlikleri çöz, tekrarları at → birim başına kota (aşılırsa hiçbir şey taşımadan ve taramayı tüketmeden `QuotaExceeded`) → `history.begin` → her öğede `revalidate`, `put`, `set_state` → `list` ile yeni çöp kimliklerini eşle → `finish`. Eşleme: işlemden önce listede olmayan ve `original_path`'i aynı olan öğe; tam bir aday yoksa `trash_id` boş kalır.

- [ ] **Step 1:** Başarısız testler (`FakeTrash`): `moves_selected_only`; `unknown_id_is_reported` (`Skipped(UnknownItem)`); `second_call_is_rejected` (`ScanExpired`, çöpte hâlâ 1 öğe); `changed_item_is_skipped`; `protected_item_is_skipped` (kayıtlı öğe bile olsa); `quota_blocks_before_any_move` (free 10 bayt, iki dosya → hata, ikisi de yerinde, geçmiş boş); `one_failure_does_not_stop` (1. `InUse`, 2. `Trashed`); `trash_unavailable_never_deletes` (dosya yerinde); `history_opened_before_move` (`put` içinde bakılınca kayıt `Pending`); `irreversible_item_rejected` (`reversible: false` → `Skipped(Blocked)`).
- [ ] **Step 2:** Run: `cargo test -p zeyra-core --test engine_clean` → FAIL; uygula; → PASS. Commit: `feat: guarded clean engine`

### Task 6: Geri alma, kalıcı silme, yarım işlem

**Files:** Modify: `engine.rs`; Test: `tests/engine_undo.rs`

**Interfaces — Produces:**

```rust
pub enum RestoreOutcome { Restored, Collision, Gone, Failed(String) }
pub enum CollisionChoice { Skip, RestoreAsCopy }
pub struct RestoreResult { pub record: i64, pub display_path: String, pub outcome: RestoreOutcome }
impl Engine {
    pub fn restore(&mut self, op: OpId, on_collision: CollisionChoice) -> Result<Vec<RestoreResult>, CoreError>;
    pub fn purge(&mut self, op: OpId) -> Result<u64 /*açılan bayt*/, CoreError>;
    pub fn recover_pending(&mut self) -> Result<usize, CoreError>;   // açılışta çağrılır
    pub fn history(&self) -> &History;
}
```

İlk çağrı `Skip` ile yapılır; `Collision` gelirse arayüz kullanıcıya sorar. `RestoreAsCopy`: var olan dosya hiç oynatılmaz; çöp öğesi aynı klasörde `ad (geri alınan).uzantı` adına getirilir. Bunun için `TrashBackend`'e `restore_as(&self, id: &OsStr, target: &Path) -> Result<(), RestoreError>` eklenir (Windows `IFileOperation::MoveItem` yeni adla; Linux `files/` içinden üzerine yazmayan taşıma, ardından `.trashinfo` kaldırma). Ad doluysa `(geri alınan 2)` diye sürer.

`recover_pending`: yol yerinde → `Skipped`; yol yok ve çöpte aynı `original_path` ile `deleted_at >= started_at - 2` olan tek öğe var → `Trashed` + kimlik; aksi → `Gone`.

- [ ] **Step 1:** Başarısız testler: `restores_to_original_path`; `collision_keeps_existing` (`Skip` → eski içerik aynı); `restore_as_copy` (iki dosya da var); `same_path_twice_restores_right_one` ("v1" sil, "v2" sil, ikinci işlemi geri al → içerik "v2"); `purge_leaves_foreign_items` (kullanıcının çöpteki öğesi kalır); `emptied_trash_reports_gone`; `crash_after_put_is_recovered` (`recover_pending() == 1`, ardından geri alma başarılı); `purge_twice_is_zero`.
- [ ] **Step 2:** Run: `cargo test -p zeyra-core --test engine_undo` → FAIL; uygula; → PASS. Commit: `feat: undo, purge and crash recovery`

### Task 7: Tarama ve ayarlar

**Files:** Create: `scan.rs`, `settings.rs`

**Interfaces — Produces:**

```rust
#[derive(Clone)] pub struct CancelToken; // new(), cancel(), is_cancelled()
pub enum ScanEvent { CategoryStarted(Category), Item(ItemView), Unreadable(u64), Finished { total: u64 } }
pub trait Rule: Send + Sync { fn category(&self) -> Category; fn scan(&self, cx: &ScanContext) -> Result<Vec<ScanItem>, CoreError>; }
pub struct ScanContext { pub dirs: KnownDirs, pub settings: Settings, pub policy: SafetyPolicy, pub cancel: CancelToken, pub now: SystemTime, pub running: Vec<String> }
pub struct KnownDirs { pub home: PathBuf, pub cache: PathBuf, pub local_data: PathBuf, pub temp: PathBuf, pub cargo_home: PathBuf }
pub fn run_scan(rules: &[Box<dyn Rule>], cx: &ScanContext, emit: &(dyn Fn(ScanEvent) + Sync)) -> Result<Vec<ScanItem>, CoreError>;
pub struct Settings { pub language: Option<String>, pub theme: Theme /*System|Light|Dark*/, pub scan_folders: Vec<PathBuf>, pub excluded: Vec<PathBuf>, pub onboarded: bool }
impl Settings { pub fn load(p: &Path) -> Self; pub fn save(&self, p: &Path) -> std::io::Result<()>; }
```

Kurallar paralel çalışır. `policy.check` geçmeyen öğe listeye girmez. Bir yol iki kuralda çıkarsa ilk kural kazanır. Boş (0 bayt) öğe gösterilmez. `scan_folders` başlangıçta boştur; proje artıkları için kullanıcı klasör seçer.

- [ ] **Step 1:** Başarısız testler: `scan_changes_nothing` (ağacın yol, boyut ve mtime dökümü önce/sonra aynı); `cancel_stops` (`Err(Cancelled)`); `does_not_enter_links`; `excluded_not_listed`; `corrupt_settings_fall_back_to_default` (bozuk dosya `.bak` olarak saklanır); `settings_roundtrip`.
- [ ] **Step 2:** Run: `cargo test -p zeyra-core scan` ve `cargo test -p zeyra-core settings` → FAIL; uygula; → PASS. Commit: `feat: scanner and settings`

### Task 8: Temizlik kuralları

**Files:** Create: `rules/{mod,temp,browser,packages,dev,crash,thumbs}.rs`; Test: her dosyada, `KnownDirs` geçici klasöre bakar

**Interfaces — Produces:** `pub fn default_rules() -> Vec<Box<dyn Rule>>`

| Kural | Öğe | Yol | Sınıf |
|---|---|---|---|
| temp | `temp`'in her üst düzey girdisi | `%TEMP%`; Linux `/tmp`'de kullanıcıya ait olanlar, tmpfs ise kural boş döner | Review |
| thumbs | klasör | Linux `~/.cache/thumbnails` | Safe |
| browser | profil başına klasör | Windows: `Google\Chrome`, `Microsoft\Edge`, `BraveSoftware\Brave-Browser` → `User Data\{Default,Profile *}\{Cache,Code Cache,GPUCache}`; `Mozilla\Firefox\Profiles\*\cache2`. Linux `~/.cache`: `google-chrome`, `microsoft-edge`, `BraveSoftware/Brave-Browser` → `{Default,Profile *}/{Cache,Code Cache}`; `mozilla/firefox/*/cache2`; ayrıca Ubuntu'nun varsayılan Snap Firefox'u `~/snap/firefox/common/.cache/mozilla/firefox/*/cache2` | Safe |
| packages | araç başına klasör | npm `%LOCALAPPDATA%\npm-cache\_cacache`, `~/.npm/_cacache`; pip `%LOCALAPPDATA%\pip\Cache`, `~/.cache/pip`; cargo `registry/cache` ve `registry/src` | Safe |
| crash | dosya | Windows `%LOCALAPPDATA%\CrashDumps\*.dmp` | Review |
| dev | klasör | `scan_folders` içinde, yanında `package.json` olan `node_modules` ve yanında `Cargo.toml` olan `target`; bulununca içine girilmez | Review |

Geçici öğenin yaşı, ağacındaki bütün oluşturma ve değişiklik tarihlerinin en yenisidir; **7 günden eski** olmalıdır. Kullanımdakiler: Linux'ta `/proc/*/fd` altında açık olan yol listelenmez; Windows'ta taşıma `InUse` ile atlanır. Tarayıcı açıksa (`sysinfo`: chrome, msedge, brave, firefox) öğe listelenir ama `blocked_by: Some("Chrome")` olur; `clean` başlamadan süreç yeniden denetlenir ve `Skipped(Blocked)` döner.

- [ ] **Step 1:** Başarısız testler: `temp_six_days_hidden_eight_days_listed`; `temp_old_dir_with_new_file_hidden`; `temp_recent_creation_old_mtime_hidden` (Windows); `browser_never_lists_user_data` (`Cookies`, `History`, `Login Data`, `Local Storage` hiçbir öğenin yolunda ya da altında yok); `running_browser_is_blocked`; `browser_started_after_scan_is_skipped`; `node_modules_without_package_json_ignored`; `nested_node_modules_counted_once`; `unknown_cache_dir_ignored` (`~/.cache/baska`); `safety_classes` (tablodaki sınıflar).
- [ ] **Step 2:** Run: `cargo test -p zeyra-core rules` → FAIL; uygula; → PASS. Commit: `feat: cleanup rules`

### Task 9: Sistem paket önbelleği (Linux)

**Files:** Create: `rules/syspkg.rs`; Modify: `engine.rs`

**Interfaces — Produces:** `pub enum PkgManager { Apt, Dnf }`, `impl PkgManager { pub fn detect() -> Option<Self>; pub fn clean_argv(&self) -> &'static [&'static str]; }`, `Engine::clean_system_packages(&mut self, scan: &str, id: &str) -> Result<u64, CoreError>`

`clean_argv`: `["pkexec", "/usr/bin/apt-get", "clean"]` ve `["pkexec", "/usr/bin/dnf", "clean", "packages"]`. Öğe boyutu `/var/cache/apt/archives/*.deb`, `/var/cache/dnf` ve `/var/cache/libdnf5` altındaki `*.rpm`. Sınıf Review, `reversible: false`; `pkexec` yoksa kural boş döner. Kabuk kullanılmaz. Açılan alan, önceki ve sonraki boyutun farkıdır. Geçmişe `Purged` yazılır.

- [ ] **Step 1:** Testler: `argv_is_fixed` (yukarıdaki diziler); `cancelled_auth_reports_failure` (çalıştırıcı trait ile taklit edilir, çıkış kodu 126 → geçmişte `Failed`); `normal_clean_rejects_it` (Görev 5'teki `Blocked`).
- [ ] **Step 2:** Run: `cargo test -p zeyra-core syspkg` → FAIL; uygula; → PASS. Gerçek komut geliştirme bilgisayarında çalıştırılmaz. Commit: `feat: package cache cleanup`

### Task 10: Tauri kabuğu

**Files:** Create: `src-tauri/{Cargo.toml,tauri.conf.json,capabilities/default.json,src/main.rs,src/commands.rs,src/state.rs}`, `ui/` (Vite React-TS), `ui/src/api.ts`

**Interfaces — Produces** (komutlar; hepsi `Result<_, CoreError>`, uzun işler arka planda):
`start_scan() -> ()`, `cancel_scan()`, `clean(scan_id, item_ids) -> CleanReport`, `clean_system_packages(scan_id, item_id) -> u64`, `restore(op, choice) -> Vec<RestoreResult>`, `purge(op) -> u64`, `list_history() -> Vec<OperationView>`, `get_settings() -> Settings`, `save_settings(settings)`, `reveal(scan_id, item_id)`.
Olaylar: `scan://event` (`ScanEvent`), `scan://done` (`{ scan_id }` veya hata), `clean://progress` (`{ done, total }`). `api.ts` bunların tipli sarmalayıcısıdır; türler `ts-rs` ile `ui/src/bindings`'e üretilir.

Hiçbir komut silinecek yol almaz. CSP: `default-src 'self'; connect-src ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'; img-src 'self' data:`. Yetkiler: `core:default` ve klasör seçimi için `dialog:allow-open`. Veri klasörü `app_data_dir()`: `history.db`, `settings.json`. Açılışta `recover_pending`. Tek örnek çalışır (`tauri-plugin-single-instance`).

- [ ] **Step 1:** Komut mantığını `AppState` yöntemlerinde tut; testler: `second_scan_cancels_first`, `clean_during_scan_is_rejected`, `settings_change_updates_policy` (yeni hariç tutulan klasör sonraki `clean`'de korunur).
- [ ] **Step 2:** Run: `cargo test -p zeyra-app` → FAIL; uygula; → PASS.
- [ ] **Step 3:** Run: `pnpm tauri dev` → "Zeyra" penceresi açılır, konsolda CSP hatası yok. Commit: `feat: tauri shell`

### Task 11: Temizlik ekranı

**Files:** Create: `ui/src/screens/Cleanup.tsx`, `ui/src/components/{Sidebar,CategoryGroup,ConfirmDialog,ResultView}.tsx`, `ui/src/i18n/{index,tr,en}.ts`, `ui/src/format.ts`, `ui/src/theme.css`; Test: yanlarında `*.test.tsx`

- [ ] **Step 1:** `frontend-design` ile ana ekran taslağını (açık ve koyu) çıkar ve **kullanıcıya göster; onay gelmeden ekran kodlanmaz**.
- [ ] **Step 2:** Başarısız testler (`api` taklit edilir):
  - Yalnızca `Safe` ve engelsiz öğeler işaretli gelir.
  - Engelli satır işaretlenemez ve "Önce Chrome'u kapat" yazar.
  - "Temizle" önce onay açar; onayda öğe sayısı ve toplam boyut var; "Vazgeç" `clean`'i çağırmaz.
  - Çift tıklama `clean`'i bir kez çağırır.
  - Sonuç: "6,1 GB çöpe taşındı. Yer, çöp boşaltılınca açılacak."; atlanan ve başarısız öğeler nedenleriyle ayrı.
  - "Zeyra'nın taşıdıklarını kalıcı sil" ikinci bir onay ister.
  - Sistem paket önbelleği ayrı düğme ve "Bu işlem geri alınamaz" onayıyla çalışır.
  - `QuotaExceeded`: "Geri Dönüşüm Kutusu'nda yeterli yer yok. Seçimi azalt veya kutuyu boşalt."
  - `formatBytes(6_549_825_126, "tr") === "6,1 GB"` (1024 tabanı).
  - `tr` ve `en` anahtarları birebir aynı.
- [ ] **Step 3:** Run: `pnpm --dir ui test` → FAIL; uygula; → PASS.
- [ ] **Step 4:** Her kategori için bir cümlelik "bu nedir, silinirse ne olur" açıklaması yaz (iki dilde). Yalnızca klavyeyle tara → seç → onayla → geri al akışını dene. Commit: `feat: cleanup screen`

### Task 12: Geçmiş, Ayarlar ve ilk açılış

**Files:** Create: `ui/src/screens/{History,Settings,Welcome}.tsx`; Test: yanlarında `*.test.tsx`

- [ ] **Step 1:** Başarısız testler: Geçmiş tarih, boyut ve sonucu gösterir; "Geri al" yalnızca `Trashed` kaydı olan işlemde var; `Collision` gelince "Burada aynı adlı bir dosya var" sorusu ("Atla" / "Kopya olarak geri al"); `Gone` → "Öğe artık çöpte değil"; Ayarlar dil, tema, taranan ve hariç tutulan klasörleri kaydeder; dil değişince metinler yeniden başlatmadan değişir; sistem dili `tr-TR` → Türkçe, `de-DE` → İngilizce; Karşılama yalnızca `onboarded == false` iken görünür.
- [ ] **Step 2:** Run: `pnpm --dir ui test` → FAIL; uygula; → PASS. Commit: `feat: history, settings, welcome`

### Task 13: Uçtan uca doğrulama

**Files:** Create: `docs/dogrulama/2026-12-temizlik.md`

- [ ] **Step 1:** Windows ve WSL Ubuntu'da (ön koşul tamamsa): `cargo fmt --check && cargo clippy --workspace -- -D warnings && cargo test --workspace` → hepsi geçer. WSL yapılmadıysa belgeye "Linux doğrulanmadı" yaz.
- [ ] **Step 2:** Run: `rg "remove_file|remove_dir" crates/zeyra-core/src src-tauri/src` → yalnızca test kodu.
- [ ] **Step 3:** `pnpm tauri dev` ile, hazırlanmış bir deneme projesinde (`package.json` + `node_modules`): tara → yalnızca onu seç → temizle → geri al → dosyalar özgün yerinde. Kullanıcının gerçek önbellekleri seçilmez.
- [ ] **Step 4:** 100.000 dosyalık geçici ağaçta tarama sırasında arayüz tıklanabilir kalır ve iptal çalışır.
- [ ] **Step 5:** Sonuçları ekran görüntüleriyle belgeye yaz. Commit: `docs: verification results`

## Bu planda doğrulanamayanlar

Gerçek Ubuntu ve Fedora masaüstü, `pkexec` ile gerçek paket temizliği ve Windows 10 denemesi sanal makine ister; kapalı test sürümünden önce plan 4'te yapılır.
