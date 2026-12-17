# UX Paket A Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tasarımın 1–10. maddeleri: geri al bildirimi, ortak iskelet, disk okuma ilerlemesi, kaldırma bekleyişi, rozetler, boş durumlar, ayar geri bildirimi, hatırlama, kısayollar, disk ipucu düzeltmeleri.

**Architecture:** Neredeyse tamamı arayüzde (React). Çekirdeğe tek ekleme `DiskUsage.files` sayacı; kabuğa tek ekleme `tauri-plugin-window-state`. Bildirim ve kısayollar uygulama düzeyinde (App.tsx) bağlam/olay dinleyicisi olarak durur.

**Tech Stack:** Rust (zeyra-core, ts-rs), Tauri 2, React + TS, Vitest + Testing Library.

**Spec:** `docs/superpowers/specs/2026-12-17-ux-gelistirmeleri-design.md`

## Global Constraints

- Her yeni metin `ui/src/i18n/tr.ts` ve `en.ts`'e birlikte eklenir; testler Türkçe metinle sorgular.
- Denetimler özel (yerel görünümlü değil), keyra-app görsel dili; hareketler `prefers-reduced-motion: reduce` altında durur.
- Silme yalnızca var olan `api.clean` / `api.cleanSafe` ile; geri alma yalnızca `api.restore(op, "skip")`.
- Commit iletilerinde `Co-Authored-By` satırı yok.
- Komutlar: çekirdek `cargo test -p zeyra-core`, arayüz `pnpm --dir ui test --run`, tür `pnpm --dir ui exec tsc --noEmit`, `cargo clippy --workspace --all-targets -- -D warnings`.

## Review Focus

1. Bildirim açıkken ikinci taşıma: eski bildirim yerini yenisine bırakır, eski "Geri al" yanlış işlemi geri almaz (op numarası bildirimle birlikte saklanır).
2. Geri al bildirimden yapıldıktan sonra sayfadaki sonuç kutusu da "geri alındı" durumuna geçer (aynı `onChanged` yolu) — çift geri alma düğmesi kalmaz.
3. `Ctrl+F` / `Ctrl+1…9` bir metin kutusu ya da açık dialog içindeyken: dialog açıksa ekran değiştirmez; `Ctrl+F` sayfada arama yoksa tarayıcının bul kutusunu engellemez.
4. Hatırlanan ekran artık yoksa ya da kurulum bitmediyse (`onboarded=false`) Ana Sayfa / karşılama açılır.
5. Eski önbellek dosyasında `files` alanı olmayan `DiskUsage` sorunsuz okunur (`#[serde(default)]`).

---

### Task 1: Geri al bildirimi

**Files:**
- Create: `ui/src/components/Toast.tsx`, `ui/src/components/Toast.test.tsx`
- Modify: `ui/src/App.tsx` (sağlayıcı), `ui/src/components/Moving.tsx`, `ui/src/useCleanup.ts`, `ui/src/i18n/{tr,en}.ts`, `ui/src/theme.css`

**Interfaces:**
- Produces: `ToastProvider({ onHistory: () => void, children })`, `useToast(): { moved(report: CleanReport, onUndone: () => void): void }`. Bildirim yalnızca `results` içinde en az bir `trashed` varsa çıkar.

- [ ] **Step 1: Failing tests** (`Toast.test.tsx`, sahte zamanlayıcıyla):
  - `"taşımadan sonra bildirim çıkar ve 8 sn sonra kaybolur"`: `role="status"` içinde `"4 GB çöpe taşındı"`; `vi.advanceTimersByTime(8000)` sonra yok.
  - `"fare üstündeyken süre durur"`: `mouseEnter` → 10 sn ilerlet → hâlâ var; `mouseLeave` + 8 sn → yok.
  - `"Geri al restore çağırır ve sonucu yazar"`: `m.restore` `{op: 7, "skip"}` ile çağrılır; metin `"Geri yüklendi"`; `onUndone` bir kez çağrılır.
  - `"kısmen geri gelince Geçmiş bağlantısı çıkar"`: restore sonucunda `skipped` varsa `"Geçmiş'te gör"` düğmesi `onHistory`'yi çağırır.
  - `"yeni bildirim eskisinin yerini alır"`: op 7 sonra op 8; Geri al → `restore(8, "skip")`.
  - Akış testi (`Files.test.tsx`'e): Büyük Dosyalar'dan taşı → bildirim; bildirimden Geri al → sayfadaki sonuç kutusunda "Geri al" düğmesi kalmaz.
- [ ] **Step 2:** `pnpm --dir ui exec vitest run src/components/Toast.test.tsx` → FAIL (modül yok).
- [ ] **Step 3:** `Toast.tsx`'i yaz; `Moving.tsx` `move` başarıyla bitince `toast.moved(r, () => { setUndoable(false); setUndone(true); onChanged(); })`; `useCleanup` `run` bitince aynısı (undo sonrası `refreshUndo`). Bildirim `Esc` ile de kapanır. Konum: alt orta, `.toast` (cam görünüm, `.disk-tip` ile aynı dil).
- [ ] **Step 4:** Testler + tüm arayüz takımı PASS.
- [ ] **Step 5:** Commit `feat: undo toast after moving to trash`.

### Task 2: Ortak iskelet

**Files:**
- Create: `ui/src/components/Skeleton.tsx`
- Modify: `ui/src/screens/{Apps,Health,Privacy,History,Home}.tsx`, `ui/src/i18n/{tr,en}.ts`, testler: `Health.test.tsx`, `Privacy.test.tsx`, `Home.test.tsx`, `Others.test.tsx`

**Interfaces:**
- Produces: `SkeletonRows({ label: string, rows?: number /* 8 */, icon?: boolean /* true */, action?: boolean /* true */ })` — `role="status" aria-busy="true" aria-label={label}`, satırlar `.skeleton-row`. Uygulamalar'daki `AppsSkeleton` buna dönüşür.

- [ ] **Step 1: Failing tests:** her ekran için veri sözü bekletilirken `getByRole("status", { name })` var ve `.skeleton-row` sayısı > 2; söz çözülünce yok. Adlar: `"Programlar yükleniyor"`, `"Başlangıç öğeleri yükleniyor"`, `"Güvenlik durumu okunuyor"`, `"Geçmiş yükleniyor"`; Ana Sayfa'da Programlar ve Uygulamalar kartları (`rows=5`, `action=false`).
- [ ] **Step 2:** İlgili test dosyalarını çalıştır → FAIL.
- [ ] **Step 3:** Bileşeni yaz, ekranlara bağla; CSS Uygulamalar'dakini kullanır.
- [ ] **Step 4:** PASS + tüm takım.
- [ ] **Step 5:** Commit `feat: shared skeleton for loading lists`.

### Task 3: Disk okuma ilerlemesi

**Files:**
- Modify: `crates/zeyra-core/src/index.rs` (`DiskUsage.files: u64` `#[serde(default)]`, `Walk` içinde `AtomicU64` dosya sayacı, ara ve son raporda dolu), `crates/zeyra-core/tests/` (var olan index testi dosyası), `ui/src/useDisks.ts`, `ui/src/screens/{DiskMap,Overview}.tsx`, `ui/src/components/ReadProgress.tsx` (yeni), `ui/src/i18n/{tr,en}.ts`

**Interfaces:**
- Produces (çekirdek): `DiskUsage { mount, parts, finished, measured_at, files: u64 }`.
- Produces (arayüz): `ReadProgress({ files: number, bytes: number, used: number })` — `role="progressbar"`, `aria-valuenow = min(99, round(bytes/used*100))`, metin `t.read.progress(files, size(bytes))` → `"128.400 dosya · 212 GB okundu"`.

- [ ] **Step 1: Failing tests:**
  - Çekirdek `index_counts_files`: 3 dosyalı geçici diskte son `DiskUsage.files == 3`; `old_usage_without_files_reads`: `files` alanı olmayan JSON → `files == 0`.
  - Arayüz: `ReadProgress` %99 tavanı (bytes > used → 99), metin biçimi; Disk Haritası okunurken `disks://usage` (`finished:false`) gelince ilerleme çubuğu görünür.
- [ ] **Step 2:** `cargo test -p zeyra-core index` ve ilgili vitest → FAIL.
- [ ] **Step 3:** Uygula; `cargo test -p zeyra-core` bağlamaları yeniden üretir.
- [ ] **Step 4:** PASS + iki takım.
- [ ] **Step 5:** Commit `feat: show disk reading progress`.

### Task 4: Kaldırma bekleyişi

**Files:** Modify `ui/src/screens/Apps.tsx`, `Apps.test.tsx`, i18n.

- [ ] **Step 1: Failing tests** (sahte zamanlayıcı): kaldırma başladıktan 42 sn sonra `"0:42"` görünür; `"Beklemeyi bırak"` tıklanınca `stillInstalled` bir daha çağrılmaz ve `"Yeniden denetle"` görünür.
- [ ] **Step 2:** FAIL.
- [ ] **Step 3:** Başlangıç zamanı `flow` içinde (`since: number`); saniyelik sayaç yalnızca `running`/`checking` iken; bırakınca `clearTimeout(timer)` + `{at:"still"}`.
- [ ] **Step 4:** PASS + takım. **Step 5:** Commit `feat: elapsed time and stop waiting while uninstalling`.

### Task 5: Kenar çubuğu rozetleri

**Files:** Modify `ui/src/components/Sidebar.tsx`, `ui/src/App.tsx`, `ui/src/screens/{Apps,Privacy}.tsx` (sonuçlarını yukarı bildirir), testler `Others.test.tsx`.

**Interfaces:** `Sidebar` yeni prop `badges: { apps?: number; privacy?: "warning" | "problem" }`. App, `api.leftovers()` ve `api.security()` sonuçlarını açılışta bir kez ve ekranlar yeni sonuç bildirdiğinde günceller.

- [ ] **Step 1: Failing tests:** kalıntı 3 → Uygulamalar düğmesinde `"3"`; güvenlikte `problem` kontrolü → Koruma düğmesinde `aria-label` içeren nokta (`"sorun var"`); hiçbiri yoksa rozet yok.
- [ ] **Step 2–4:** FAIL → uygula → PASS. **Step 5:** Commit `feat: sidebar badges for leftovers and protection`.

### Task 6: Boş durumlar

**Files:** Modify `ui/src/screens/{Home,Overview}.tsx`, testler `Home.test.tsx`, `Care.test.tsx`, i18n.

- [ ] **Step 1: Failing tests:** `scanOnStart:false` ile açılış → Ana Sayfa'da `"Henüz taranmadı"` ve `"Şimdi tara"`; tıklanınca bakım başlar (`m.startScan` çağrılır) ve ekran Akıllı Bakım'a geçer; Akıllı Bakım'da aynı metin, özet geldiğinde kaybolur.
- [ ] **Step 2–4:** FAIL → uygula (özet `null` ve adım `idle` iken) → PASS. **Step 5:** Commit `feat: empty states before the first scan`.

### Task 7: Ayarlar geri bildirimi

**Files:** Modify `ui/src/screens/Settings.tsx`, `ui/src/App.tsx` (`change` sonucu), `SettingsNew.test.tsx`, i18n.

- [ ] **Step 1: Failing tests:** bir ayar değişince `role="status"` `"Kaydedildi"`, 1,5 sn sonra yok; `setSelfStartup` reddedilince hata metni görünür ve `selfStartup` yeniden çağrılır; istek sürerken anahtar `disabled`.
- [ ] **Step 2–4:** FAIL → uygula (`change` `Promise<boolean>` döner) → PASS. **Step 5:** Commit `feat: saved confirmation and visible startup errors in settings`.

### Task 8: Hatırlama

**Files:** Modify `ui/src/App.tsx`, `src-tauri/Cargo.toml`, `src-tauri/src/main.rs`, `src-tauri/capabilities/*.json`, test `Others.test.tsx`.

- [ ] **Step 1: Failing tests:** `localStorage["zeyra.screen"]="apps"` ile açılış → Uygulamalar açık; geçersiz değer (`"yok"`) → Ana Sayfa; ekran değişince anahtar güncellenir.
- [ ] **Step 2–4:** FAIL → uygula → PASS. Pencere durumu: `tauri-plugin-window-state = "2"`, `.plugin(tauri_plugin_window_state::Builder::default().build())`; `cargo build -p zeyra-app` başarılı; gerçek uygulamada pencere boyutu değiştirilip yeniden açılınca korunur (elle doğrulama).
- [ ] **Step 5:** Commit `feat: remember the last screen and window size`.

### Task 9: Klavye

**Files:** Create `ui/src/useShortcuts.ts`; Modify `ui/src/App.tsx`, `Sidebar.tsx` (`title` içinde kısayol), `theme.css` (`:focus-visible` halkaları), test `Others.test.tsx`.

**Interfaces:** `useShortcuts({ go: (s: Screen) => void, enabled: boolean })`. Sıra: home, overview, cleanup, large, duplicates, map, health, apps, privacy → `Ctrl+1…9`; `Ctrl+,` → settings; `Ctrl+F` → sayfadaki `input[type=search]` varsa odak + `preventDefault`, yoksa dokunmaz. Açık `dialog[open]` varken hiçbiri çalışmaz.

- [ ] **Step 1: Failing tests:** `Ctrl+8` → Uygulamalar; `Ctrl+,` → Ayarlar; Uygulamalar'da `Ctrl+F` → arama kutusu odakta; dialog açıkken `Ctrl+1` ekranı değiştirmez; kenar çubuğu düğmesinin `title`'ı `"Ctrl+8"` içerir.
- [ ] **Step 2–4:** FAIL → uygula → PASS. **Step 5:** Commit `feat: keyboard shortcuts`.

### Task 10: Disk ipucu düzeltmeleri

**Files:** Modify `ui/src/screens/Overview.tsx` (`Disk`), `theme.css`, `Overview.test.tsx`.

- [ ] **Step 1: Failing tests:** açıklama listesindeki bir öğe `tabIndex=0`, odaklanınca ipucu açılır, `blur` ile kapanır; ipucu açıkken tür veriden kalkarsa çubukta `hovering` sınıfı kalmaz; ipucunun `left` değeri `[0, sarmalayıcı genişliği]` aralığına sıkıştırılır (ölçüm `getBoundingClientRect` taklidiyle); `resize` olayında yeniden hesaplanır.
- [ ] **Step 2–4:** FAIL → uygula (ipucu konumu piksel yerine tür adıyla tutulur, konum her çizimde parçadan ölçülür) → PASS. **Step 5:** Commit `fix: disk tooltip keyboard access and edges`.

## Kapanış

- Tüm takımlar: `cargo test -p zeyra-core`, `pnpm --dir ui test --run`, `tsc --noEmit`, clippy → hepsi temiz.
- Gerçek uygulamada (CDP) ekran görüntüleri: bildirim, iskelet (Sağlık), disk ilerlemesi, rozetler, boş durum, "Kaydedildi" → `docs/dogrulama/2026-12-ux-paket-a.md` + görüntüler.
- Bağımsız inceleme (opus), önemli bulgular RED→GREEN, küçükler `docs/kararlar-ve-ertelenenler.md`.
