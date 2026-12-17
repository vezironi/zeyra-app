# Temizlik sürümü doğrulaması

Tarih: 2026-12-17 · Dal: `cekirdek-ve-temizlik` · Sistem: Windows 11 Pro

## Sonuçlar

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri (`cargo test -p zeyra-core -- --test-threads=1`) | 115/115; gerçek Geri Dönüşüm Kutusu testleri dahil |
| Arayüz testleri (`pnpm test`) | 25/25 |
| `cargo fmt --check`, `cargo clippy -D warnings` | Temiz |
| Üretim kodunda `remove_file` / `remove_dir` | Yok |
| Gerçek uygulamada tara, seç, taşı, geri al | Geçti; dosya bayt bayt aynı döndü |
| Konsol hatası (CSP dahil) | Yok |
| 100.000 dosyalık klasör | 11,7 sn (geliştirme derlemesi); arayüz en fazla 33 ms duraklıyor |
| Taramayı durdurma | 0,2 sn |
| Bozuk ayar dosyası | Uyarı gösteriliyor, eskisi `.bak` olarak kalıyor |
| Açılamayan geçmiş dosyası | Uygulama sessizce kapanmıyor, uyarı penceresi çıkıyor |

Uçtan uca denemede yalnızca hazırlanmış örnek proje taşındı. Gerçek önbellekler tarandı, hiçbiri taşınmadı.

## Denemede bulunan ve düzeltilen

İptal edilen taramanın geç gelen sonuçları yenisine karışıp öğeleri iki kez gösteriyordu. Her tarama artık kendi numarasını taşıyor (`ui/src/api.test.ts`).

Son bağımsız denetimin beş önemli bulgusu ve bir veri kaybı riski de testle yeniden üretilip düzeltildi.

## Doğrulanmayanlar

- **Linux doğrulanmadı.** Çekirdek yalnızca tür denetiminden geçti, hiçbir test Linux'ta çalıştırılmadı.
- Yalnızca klavyeyle tam akış elle denenmedi.
- Gerçek kota aşımı, OneDrive, çıkarılabilir diskler, Windows 10.

## Ekranlar

![Karşılama](k1-karsilama.png)
![Tarama sonucu](k4-sonuc.png)
![Taşındı](k6-tasindi.png)
![Geçmiş](k7-gecmis.png)
![Ayarlar](k8-ayarlar.png)
