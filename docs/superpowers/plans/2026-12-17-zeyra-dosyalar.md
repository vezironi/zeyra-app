# Zeyra Dosyalar: Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Büyük Dosyalar, Kopyalar ve Disk Haritası; bütün disklerde, mevcut silme ve geri alma motoruyla.

**Architecture:** Disk bir kez gezilir (`index.rs`) ve bellekte tutulur: türlere göre toplamlar, klasör ağacı, 1 MB üstü kullanıcı dosyaları. Üç ekran bu dizinden beslenir. Silme yalnızca `Engine::clean` üzerinden, tarama ve öğe kimliğiyle yapılır.

**Spec:** `docs/superpowers/specs/2026-12-16-zeyra-design.md`, özellikle 5.3, 5.4, 6 ve 11.

## Global Constraints

- 6. bölümdeki 11 kural geçerlidir. Bu araçların öğeleri `Tool::Browse` ile denetlenir.
- Hiçbir büyük dosya veya kopya önceden seçilmez.
- Her kopya grubunda en az bir dosya kalır; kuralı çekirdek uygular.
- Yalnızca bulutta duran dosya okunmaz. Dizin gezisi dosya içeriği okumaz; içerik yalnızca aynı boyuttaki kopya adayları için okunur.
- Kopyalar: en az 1 MB; boyut, baş ve son 64 KB özeti, sonra tam BLAKE3. Hard link kopya sayılmaz.
- Kopya aramasına belge, fotoğraf, video, müzik ve arşivler girer; program dosyaları girmez.

## Review Focus

1. **Kalan kopya taramadan sonra silinmiş veya değişmiş:** diğer kopya taşınmaz.
2. **Grubun tamamı seçilmiş:** biri yerinde kalır.
3. **Taşınabilir program klasörü** (`.exe` ve `.dll` yan yana): içindeki dosyalar kopya diye önerilmez.
4. **Haritada program veya sistem klasörü:** taşınamaz, nedeni söylenir.
5. **Harita açıkken klasör dışarıdan silinmiş:** hata yerine liste güncellenir.

## Görevler

- [ ] **1. Dizin:** `usage.rs` → `index.rs`. `index_disk(mount, home, cancel, progress) -> Option<DiskIndex>`; `DiskIndex { parts, tree: Tree, files: Vec<FileRec> }`. Testler: klasör toplamları, yollar, kullanıcı dosyası süzgeci, taşınabilir program.
- [ ] **2. Motor:** `ScanSlot { Cleanup, Large, Duplicates, Map }` ayrı taramalar; `ScanItem.group`; `Reason::LastCopy`. Testler: Review Focus 1 ve 2, taramalar birbirini geçersiz kılmaz.
- [ ] **3. Kopya bulucu:** `duplicates.rs`, `find(files, cancel, progress) -> Option<Vec<Vec<FileRec>>>`. Testler: aynı boyut farklı içerik, yalnızca ortası farklı, hard link, okunurken değişen, iptal.
- [ ] **4. Uygulama katmanı ve komutlar:** `build_index`, `large_files`, `find_duplicates`, `duplicates`, `map_list`, `map_pick`.
- [ ] **5. Ekranlar:** Büyük Dosyalar, Kopyalar, Disk Haritası; ortak taşıma ve geri alma.
- [ ] **6. Doğrulama:** gerçek disklerde ölçüm, örnek dosyalarla uçtan uca deneme, bağımsız güvenlik denetimi.
