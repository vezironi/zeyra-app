# Zeyra Ana Sayfa ve Simgeler: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bütün sayfaların özetini gösteren yeni Ana Sayfa ve uygulama, başlangıç öğesi ve program listelerinde gerçek uygulama simgeleri.

**Architecture:** Çekirdekte `icons.rs`: simge kaynağı (`IconSource`) listeleme sırasında kaydedilir; arayüz yalnızca tür ve kimlik yollar (`icons(kind, ids)`), çekirdek kaynağı kendi son listesinden bulur, 32 px PNG veri adresine çevirir ve önbelleğe alır. Arayüzde `useIcons` kancası ve `AppIcon` bileşeni; simge yoksa renkli kare. Ana Sayfa mevcut kancaları (`useCleanup`, `useCare`, `useDisks`) ve hafif api çağrılarını birleştirir.

**Tech Stack:** Rust (`windows` 0.62 Win32 GDI/Shell, `png`, `base64`), React + TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-17-ana-sayfa-design.md`; taslak `docs/tasarim/ana-sayfa.png`.

## Global Constraints

- Ana Sayfa hiçbir şeyi taşımaz veya silmez (Son taşıma kartındaki mevcut "Geri al" hariç); disk gezisi ve kopya araması başlatmaz.
- Simge isteği yol içermez: `IconKind { App, Startup, Process }` ve kimlik (uygulama kimliği, başlangıç kimliği, program adı). Kimlik son listede yoksa `None`.
- Simge: 32×32 PNG, `data:image/png;base64,...`; Linux SVG ise `data:image/svg+xml;base64,...`. Okunamayan veya 512 KB'tan büyük kaynak `None`.
- Uyarı eşiği: diskte %10'dan az boş yer.
- Commit mesajlarına ortak yazar satırı eklenmez.

## Review Focus

1. **Simge isteğiyle rastgele dosya okunabilir mi:** hayır; yalnızca son listedeki kayıtların kaynakları. (Görev 1 testi)
2. **`DisplayIcon` biçimleri** (`"C:\a b\x.exe",0`, `C:\x.ico`, `%SystemRoot%\...`, eksi sıra `-101`): doğru dosya, yoksa `None`, çökme yok. (Görev 1 testi)
3. **Yüzlerce uygulama:** simgeler görünür satırlar için toplu ve önbellekli istenir; liste donmaz. (Görev 2 testi: tek istek)
4. **Ana Sayfa'da veri yokken** (tarama sürüyor, güvenlik okunamadı, disk dizini yok): kutular "—" veya "Aranmadı" der, sayı uydurmaz. (Görev 3 testi)
5. **Ana Sayfa açılınca ağır iş başlamaz:** `buildIndex(true)` ve `findDuplicates` çağrılmaz. (Görev 3 testi)

---

### Task 1: Simgeler (çekirdek)

**Files:**
- Create: `crates/zeyra-core/src/icons.rs`
- Modify: `crates/zeyra-core/Cargo.toml` (`png = "0.18"`, `base64 = "0.22"`; `windows` özellikleri `Win32_Graphics_Gdi`, `Win32_UI_WindowsAndMessaging`, `Win32_Storage_FileSystem` zaten var), `apps/mod.rs` (`AppRecord.icon: Option<IconSource>`), `apps/windows.rs` (`DisplayIcon`), `apps/store.rs` (`Logo`), `apps/linux.rs` (`Icon=`), `startup/*` (komuttaki program veya `.desktop` `Icon=`; App tarafında kaynak eşlemesi), `health.rs` (program başına en çok bellekli sürecin `exe` yolu), `app.rs` (önbellek alanı)
- Test: `crates/zeyra-core/tests/icons.rs`

**Interfaces:**
- Produces:
  ```rust
  #[derive(Clone, PartialEq, Eq, Hash)] pub enum IconSource { File { path: PathBuf, index: i32 }, Image(PathBuf), Named(String) }
  #[derive(Deserialize, TS)] pub enum IconKind { App, Startup, Process }
  pub fn parse_display_icon(s: &str) -> Option<IconSource>     // "yol,sıra", tırnak, %ortam%
  pub fn store_logo(declared: &Path) -> Option<PathBuf>          // tam ad yoksa .scale-100/.scale-200/.targetsize-32 varyantları
  pub fn find_named(name: &str, roots: &[PathBuf]) -> Option<PathBuf> // hicolor 48/64/128/scalable, pixmaps
  pub fn render(src: &IconSource) -> Option<String>              // veri adresi
  impl App { pub fn icons(&self, kind: IconKind, ids: &[String]) -> Vec<Option<String>> }
  ```
  Windows çizimi: `ExtractIconExW` (dosya + sıra; `.lnk` ve sırasız için `SHGetFileInfoW`), `GetIconInfo` + `GetDIBits` ile 32 bit BGRA → RGBA → `png`. Önbellek: `Mutex<HashMap<IconSource, Option<String>>>`.
- [ ] **Step 1: Testleri yaz:** `display_icon_forms` (`"C:\a b\x.exe",0` → File(.., 0); `C:\x.ico` → Image veya File; `C:\y.dll,-101` → index -101; `%SystemRoot%\notepad.exe` genişler; boş → None); `renders_system_exe` (`#[cfg(windows)]` `%SystemRoot%\explorer.exe` → `data:image/png;base64,` ile başlar, çözülünce 32×32 PNG); `missing_file_is_none`; `store_logo_variants` (geçici klasörde yalnızca `Logo.scale-200.png` → o bulunur); `named_icon_lookup` (geçici hicolor ağacında `48x48/apps/x.png` bulunur, `scalable/apps/y.svg` svg veri adresi); `icons_only_for_listed_ids` (sahte kaynakla `icons(App, ["yok"])` → `[None]`, listelenen → `Some`; kimlik yerine yol vermek → `None`).
- [ ] **Step 2:** → derleme hatası. **Step 3:** uygula. **Step 4:** `cargo test -p zeyra-core --test icons --test apps_windows --test apps_linux` → geçer.
- [ ] **Step 5: Commit:** `feat: app icons from the core`

### Task 2: Simgeler (arayüz)

**Files:**
- Create: `ui/src/useIcons.ts`, `ui/src/components/AppIcon.tsx`
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/main.rs`, `ui/src/api.ts`, `ui/src/screens/Apps.tsx`, `ui/src/screens/Health.tsx`, `ui/src/test-app.tsx`, `ui/src/theme.css`, testler

**Interfaces:**
- Produces: Tauri `icons(kind, ids)`; `api.icons(kind: IconKind, ids: string[]): Promise<(string | null)[]>`; `useIcons(kind, ids): Record<string, string | null>` (yeni kimlikler tek toplu istekle, sonuçlar modül düzeyinde önbellekte); `AppIcon({ src, name, size })` — `src` yoksa adın ilk harfiyle renkli kare.
- [ ] **Step 1: Testleri yaz:** `apps_show_icons` (bir uygulamanın simgesi var → `img` alt=""; olmayanın harfli karesi); `one_request_for_many` (40 uygulama → `api.icons` bir kez); `startup_and_programs_have_icons`.
- [ ] **Step 2:** → başarısız. **Step 3:** uygula. **Step 4:** `pnpm --dir ui test`, `tsc --noEmit`, `cargo clippy --workspace --all-targets -- -D warnings` → geçer.
- [ ] **Step 5: Commit:** `feat: show app icons in lists`

### Task 3: Ana Sayfa

**Files:**
- Create: `ui/src/screens/Home.tsx`, `ui/src/screens/Home.test.tsx`
- Modify: `ui/src/components/Sidebar.tsx` (`"home"` en üstte, `House` ikonu, `#2f6fe0`), `ui/src/App.tsx` (başlangıç ekranı `"home"`), `ui/src/i18n/{tr,en}.ts`, `ui/src/theme.css` (`.home`, `.stats`, `.stat`, `.alerts`, `.cards` — taslaktaki kurallar), mevcut testlerin açılış ekranı varsayımları

**Interfaces:**
- Consumes: `CleanupState`, `CareState`, `DisksState`, `api.health`, `api.security`, `api.startupItems`, `api.apps`, `api.largeFiles` (yalnızca dizin hazırsa: `f.index === "ready"`), `api.listHistory`, `useIcons`.
- Metin (tr): taslaktaki gibi; "Korunuyor" / "Uyarı var" / "Sorun var"; "{n} öğe" / "{m} öğeden"; uyarılar "{disk} diskinde %{n} boş yer kaldı", "{n} uygulama kalıntısı bulundu", güvenlik satırının metni.
- [ ] **Step 1: Testleri yaz:** `opens_on_home`; `stat_tiles_navigate` (her kutu doğru ekranı açar); `unknown_values_show_dash` (güvenlik okunamadı → "—"; disk dizini yok → "Aranmadı"); `alerts_only_when_needed` (her şey yolundayken uyarı yok; %8 boş disk → uyarı); `no_heavy_work` (`buildIndex(true)` ve `findDuplicates` çağrılmaz); `last_move_card_undo` (mevcut `OperationActions`).
- [ ] **Step 2:** → başarısız. **Step 3:** uygula. **Step 4:** `pnpm --dir ui test`, `tsc --noEmit` → geçer.
- [ ] **Step 5: Commit:** `feat: home page`

### Task 4: Doğrulama

**Files:**
- Create: `docs/dogrulama/2026-12-ana-sayfa.md`, `docs/dogrulama/ana-sayfa.png`, `docs/dogrulama/uygulama-simgeleri.png`

- [ ] **Step 1:** Uygulamayı çalıştır, Ana Sayfa'yı taslakla karşılaştır; simgelerin Uygulamalar, Başlangıç öğeleri ve programlarda göründüğünü kontrol et; ekran görüntüleri.
- [ ] **Step 2:** Bağımsız denetim (en yetenekli model): Review Focus ve "simge okuma yoluyla çekirdek dışarıdan seçilen bir dosyayı okuyabilir mi?".
- [ ] **Step 3:** Bulguları testle düzelt; `cargo test --workspace`, `pnpm --dir ui test`; commit `docs: verification of the home page and icons`.
