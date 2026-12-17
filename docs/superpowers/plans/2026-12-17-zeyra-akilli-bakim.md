# Zeyra Akıllı Bakım: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Tek düğme Temizlik, Büyük Dosyalar ve Kopyalar taramalarını çalıştırır ve özetler; tek onay yalnızca Güvenli öğeleri çöpe taşır.

**Architecture:** Özet çekirdekte hesaplanır (`care.rs`): Temizlik taramasının öğeleri, bellekteki disk dizini ve son kopya karşılaştırması okunur; yeni tarama kaydedilmez, böylece Büyük Dosyalar ve Kopyalar ekranlarının açık taramaları geçersiz olmaz. "Güvenli olanları taşı" çekirdekte seçilir (`App::clean_safe`); arayüz öğe listesi göndermez. Genel Bakış ekranı Akıllı Bakım olur; işi `useCare` yürütür.

**Tech Stack:** Rust (`zeyra-core`), Tauri 2, React + TypeScript, Vitest, ts-rs.

**Spec:** `docs/superpowers/specs/2026-12-16-zeyra-design.md`, özellikle 4, 5.1, 6 ve 11 (madde 2).

## Global Constraints

- 6. bölümdeki 11 kural geçerlidir. Taşıma yalnızca `Engine::clean` üzerinden yapılır.
- "Hepsini tek düğmeyle tarar; yalnızca güvenli olanları tek onayla taşır." İncele sınıfındaki hiçbir öğe, kopya veya büyük dosya bu düğmeyle taşınmaz.
- "Yer açılabilir" toplamı: aynı dosya bir kez sayılır; kopyalarda korunan dosya düşülür; Büyük Dosyalar toplama girmez ve "Ayrıca 12 büyük dosya var" gibi ayrı gösterilir.
- Onay, öğe sayısı ve toplam boyutu gösterir. Sonuç ekranı mevcut `ResultView`'dur (Geri al, kalıcı sil).
- Zeyra ile kaldırılmış uygulamaların kalıntıları bu pakette yoktur: Uygulamalar (paket 4) gelince eklenir. `docs/kararlar-ve-ertelenenler.md`'ye yazılır.
- Açılışta yalnızca bugünkü kadar iş yapılır (Temizlik taraması ve bir günden eski ölçüm); kopya karşılaştırması yalnızca düğmeyle başlar.
- Bütün metinler Türkçe ve İngilizce; denetimler mevcut özel bileşenlerdir.

## Review Focus

1. **Tarayıcı taramadan sonra açıldı:** tek onaylı taşımada tarayıcı önbelleği taşınmaz, sonuçta nedeniyle görünür; diğerleri taşınır. (Görev 2 testi)
2. **Onayda yazan ile taşınan aynı olmalı:** onaydaki sayı ve boyut çekirdeğin `CareSummary.safe` değeridir; `clean_safe` tam olarak o öğeleri seçer. (Görev 2 testi)
3. **Kopya, bir Temizlik öğesinin içinde:** toplamda bir kez sayılır. (Görev 1 testi)
4. **Kopya araması iptal edildi veya hiç yapılmadı:** kopya satırı "0" değil "aranmadı" der; toplam yalnızca bilinenleri sayar. (Görev 1 ve 4 testleri)
5. **Bakım sürerken düğmeye yeniden basma veya ekran değiştirme:** düğme kapalıdır; iş App düzeyindeki kancalarda sürer ve geri dönünce özet görünür. (Görev 4 testi)

---

### Task 1: Özet

**Files:**
- Create: `crates/zeyra-core/src/care.rs`
- Modify: `crates/zeyra-core/src/lib.rs`, `crates/zeyra-core/src/files.rs`, `crates/zeyra-core/src/engine.rs`
- Test: `crates/zeyra-core/tests/care.rs`

**Interfaces:**
- Consumes: `Engine` Cleanup taraması, `FileTools.indexes`, `FileTools.duplicates`, `files::item`.
- Produces:
  - `Engine::slot_items(&self, slot: ScanSlot) -> Option<(&ScanId, &[ScanItem])>`
  - `files.rs`: `App::large_candidates(&self) -> Vec<(ScanItem, FileView)>` ve `App::duplicate_candidates(&self) -> Vec<Vec<(ScanItem, FileView)>>` (yalnızca 2+ dosyalı geçerli gruplar). `large_files()` ve `duplicates()` bunları kullanır; davranışları değişmez.
  - `care.rs`:
    ```rust
    #[derive(Serialize, TS)] #[serde(rename_all = "camelCase")] #[ts(export)]
    pub struct Amount { pub count: u32, #[ts(type = "number")] pub bytes: u64 }
    pub struct CareSummary {
        pub scan_id: Option<ScanId>,   // Temizlik taraması; yoksa None
        pub safe: Amount,              // clean_safe'in taşıyacakları
        pub review: Amount,            // Temizlik'in geri kalanı
        pub duplicates: Option<Amount>,// count = grup sayısı, bytes = korunan dışındakiler; aranmadıysa None
        pub large: Option<Amount>,     // dizin yoksa None; toplama girmez
        pub freeable_bytes: u64,       // safe + review + duplicates, tekrarsız
    }
    impl App { pub fn care_summary(&self) -> CareSummary }
    ```
  - `pub(crate) fn is_safe_pick(item: &ScanItem) -> bool`: `safety == Safe && blocked_by.is_none() && reversible`. Görev 2 de kullanır.

Tekrar kuralı: kopya dosyası, yolu bir Temizlik öğesinin yolunun altında (veya aynı) ise sayılmaz. Grup katkısı = sayılan dosyaların toplamı eksi en büyüğü (hard link'li kopya `files.rs`'deki gibi zaten küçük görünür).

- [x] **Step 1: Testleri yaz** (`tests/care.rs`, `tests/files.rs`'deki `setup`, `put`, `index` yardımcılarını `common`'a taşıyarak):
  - `empty_before_anything_runs`: `care_summary()` → `scan_id == None`, `duplicates == None`, `large == None`, `freeable_bytes == 0`.
  - `safe_and_review_are_split`: Temizlik taramasına bir Safe (3 bayt), bir Review (5 bayt) ve `blocked_by: Some("chrome")` olan bir Safe (7 bayt) kaydet → `safe == {1, 3}`, `review == {2, 12}`.
  - `kept_copy_is_not_counted`: 3 × 2 MB aynı içerik, dizin + `find_duplicates` → `duplicates == Some({1, 4 MB})`, `freeable_bytes == 4 MB`.
  - `copy_inside_cleanup_item_counted_once`: kopyalardan biri bir Temizlik öğesinin klasöründe → `freeable_bytes` o dosyayı bir kez sayar.
  - `large_files_stay_out_of_total`: 80 MB dosya → `large == Some({1, 80 MB})`, `freeable_bytes` değişmez.
  - `summary_does_not_expire_open_lists`: `large_files()` ve `duplicates()` al, `care_summary()` çağır, ardından eski `scan_id` ile `clean` başarılı olur.
- [x] **Step 2: Çalıştır, başarısız olduğunu gör:** `cargo test -p zeyra-core --test care` → derleme hatası (`care_summary` yok).
- [x] **Step 3: Uygula** (`slot_items`, iki aday işlevi, `care.rs`).
- [x] **Step 4: Çalıştır:** `cargo test -p zeyra-core` → hepsi geçer (`tests/files.rs` dahil).
- [x] **Step 5: Commit:** `feat: smart care summary in the core`

### Task 2: Tek onayla taşıma

**Files:**
- Modify: `crates/zeyra-core/src/care.rs`
- Test: `crates/zeyra-core/tests/care.rs`

**Interfaces:**
- Consumes: `is_safe_pick`, `App::clean`.
- Produces: `App::clean_safe(&self, scan: &str, progress: &mut dyn FnMut(usize, usize)) -> Result<CleanReport, CoreError>`. Taramanın Cleanup yuvasındaki güncel tarama olmadığı durumda `CoreError::ScanExpired`. Seçim `is_safe_pick` ile yapılır, sonra `self.clean`.

- [x] **Step 1: Testleri yaz:**
  - `moves_only_safe`: Safe, Review ve `reversible: false` öğe → yalnızca Safe çöpte; diğer ikisi yerinde.
  - `moved_matches_summary`: `care_summary().safe.count == report.results.len()` ve `safe.bytes == report.trashed_bytes`.
  - `browser_opened_after_scan_is_skipped`: Safe öğenin `owner: Some("chrome")`; `Engine::with_process_probe` "chrome" döndürür → o öğe `Outcome::Skipped(Reason::Blocked)`, diğer Safe öğe taşınır.
  - `stale_scan_is_rejected`: yeni `begin_scan` sonrası eski kimlikle → `ScanExpired`, hiçbir dosya taşınmaz.
  - `other_slot_scan_is_rejected`: `large_files().scan_id` ile → `ScanExpired`.
- [x] **Step 2: Çalıştır, başarısız olduğunu gör:** `cargo test -p zeyra-core --test care`.
- [x] **Step 3: Uygula.** (Taramada süreç denetimi için `App`'e test kurucusu gerekiyorsa `App::open` imzası değişmez; `pub fn with_process_probe(self, ..) -> Self` eklenir.)
- [x] **Step 4: Çalıştır:** `cargo test -p zeyra-core` → geçer.
- [x] **Step 5: Commit:** `feat: move every safe item with one confirmation`

### Task 3: Komutlar ve bağlar

**Files:**
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/main.rs`, `ui/src/api.ts`, `ui/src/api.test.ts`
- Create: `ui/src/bindings/CareSummary.ts`, `ui/src/bindings/Amount.ts` (ts-rs üretir)

**Interfaces:**
- Produces:
  - Tauri: `care_summary() -> CareSummary`; `clean_safe(scan_id) -> Result<CleanReport, CoreError>`, ilerlemeyi `clean` gibi `clean://progress` ile yollar.
  - `api.careSummary(): Promise<CareSummary>`, `api.cleanSafe(scanId: string): Promise<CleanReport>`.

- [x] **Step 1:** `api.test.ts`'e `cleanSafe` için: `invoke` `"clean_safe"` ve `{ scanId }` ile çağrılır; öğe listesi gönderilmez.
- [x] **Step 2:** `pnpm --dir ui test api` → başarısız.
- [x] **Step 3:** Komutları ve sarmalayıcıları ekle; `cargo test -p zeyra-core` bağları `ui/src/bindings` altına üretir.
- [x] **Step 4:** `pnpm --dir ui test` ve `cargo build -p zeyra` → geçer.
- [x] **Step 5: Commit:** `feat: smart care commands`

### Task 4: Akıllı Bakım ekranı

**Files:**
- Create: `ui/src/useCare.ts`, `ui/src/screens/Care.test.tsx`
- Modify: `ui/src/screens/Overview.tsx` (ekran adı Akıllı Bakım; dosya adı ve `Screen` değeri `"overview"` kalır), `ui/src/useCleanup.ts`, `ui/src/App.tsx`, `ui/src/i18n/tr.ts`, `ui/src/i18n/en.ts`, `ui/src/screens/Overview.test.tsx`, `ui/src/test-app.tsx`

**Interfaces:**
- Consumes: `CleanupState`, `FilesState`, `DisksState`, `api.careSummary`, `api.cleanSafe`.
- Produces:
  - `useCleanup`: `moveSafe(): Promise<void>` — `move()` gibi, `api.cleanSafe(scanId)` ile.
  - `useCare(c: CleanupState, f: FilesState, d: DisksState)` → `{ step: "idle" | "cleanup" | "disks" | "duplicates" | "ready", summary: CareSummary | null, start(): void, refresh(): void }`.
    - `start()`: `c.scan()` ve `f.read(true)` (bu gezi disk ölçümünü de yayar; `d.remeasure()` ayrıca çağrılmaz, aksi halde diskler iki kez gezilir). Dizin hazır olunca `f.search()`. Kopya araması bitince (veya iptalde) ve Temizlik taraması hazırken `api.careSummary()`.
    - `refresh()`: yalnızca `api.careSummary()`; Temizlik taraması her bittiğinde ve taşıma sonrası çağrılır.
- Metin (tr): menü ve başlık "Akıllı Bakım"; düğme "Bakımı başlat" / "Yeniden tara"; adımlar "Önbellekler taranıyor", "Diskler okunuyor", "Kopyalar karşılaştırılıyor"; özet "{toplam} yer açılabilir", "{güvenli} güvenli · {incele} incelemeni bekliyor"; satırlar Güvenli öğeler, İncelenecekler (→ Temizlik), Kopyalar (→ Kopyalar; aranmadıysa "Aranmadı"), "Ayrıca {n} büyük dosya var" (→ Büyük Dosyalar, toplama girmez); birincil düğme "Güvenli olanları çöpe taşı"; onay "{n} öğe, {boyut} çöpe taşınacak. İncelenecekler, kopyalar ve büyük dosyalar taşınmaz." İngilizcesi aynı anlamda.

- [x] **Step 1: Testleri yaz** (`Care.test.tsx`, `test-app.tsx`'teki sahte api ile):
  - `start_runs_all_three`: düğme → `startScan`, `buildIndex(true)` çağrılır, `measureDisks(true)` çağrılmaz; `index://done` → `findDuplicates`; `duplicates://done` → `careSummary`.
  - `button_is_disabled_while_working`: iş sürerken "Bakımı başlat" kapalı; ekran değişip dönünce adım korunur.
  - `confirm_shows_core_numbers`: özet `safe {3, 6,1 GB}` → onay "3 öğe" ve "6,1 GB" der; onay → `cleanSafe(scanId)`; sonuç ekranı görünür.
  - `no_safe_items_no_button`: `safe.count == 0` → birincil düğme yok.
  - `duplicates_not_searched`: `duplicates: null` → satır "Aranmadı", toplamda kopya yok.
  - `large_files_are_separate`: "Ayrıca 2 büyük dosya var" bağlantısı Büyük Dosyalar'a gider; toplam değişmez.
- [x] **Step 2:** `pnpm --dir ui test Care` → başarısız.
- [x] **Step 3:** Uygula. Disk kartları ekranda kalır. Mevcut `Overview.test.tsx` beklentilerini yeni ada göre güncelle.
- [x] **Step 4:** `pnpm --dir ui test` ve `pnpm --dir ui exec tsc --noEmit` → geçer.
- [x] **Step 5: Commit:** `feat: smart care screen`

### Task 5: Doğrulama

**Files:**
- Create: `docs/dogrulama/2026-12-bakim.md`, `docs/dogrulama/akilli-bakim.png`
- Modify: `docs/kararlar-ve-ertelenenler.md`

- [x] **Step 1:** Uygulamayı Windows'ta çalıştır; gerçek disklerde bakımı başlat, süreleri ve özetteki sayıları yaz; Temizlik, Kopyalar ve Büyük Dosyalar ekranlarındaki toplamlarla karşılaştır.
- [x] **Step 2:** Örnek dosyalarla uçtan uca: güvenli öğeler taşınır, İncele öğeleri ve kopyalar yerinde kalır, Geri al hepsini döndürür. Tarayıcı açıkken deneme: önbelleği atlanır.
- [x] **Step 3:** Bağımsız denetim (taze bakış, en yetenekli model): Review Focus'taki beş madde ve "İncele öğesi tek onayla taşınabilir mi?" sorusu. Bulguları düzelt.
- [x] **Step 4:** Kararlar belgesine ekle: kalıntılar paket 4'e ertelendi; Akıllı Bakım, Temizlik ekranındaki seçimleri değil bütün Güvenli öğeleri taşır; özet yeni tarama kaydetmez.
- [x] **Step 5:** `cargo test --workspace`, `pnpm --dir ui test`, ardından commit: `docs: verification of smart care`
