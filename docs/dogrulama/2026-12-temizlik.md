# Temizlik sürümü doğrulaması

Tarih: 2026-12-17 · Dal: `cekirdek-ve-temizlik` · Sistem: Windows 11 Pro

## Sonuçlar

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri (`cargo test -p zeyra-core -- --test-threads=1`) | 122/122; gerçek Geri Dönüşüm Kutusu testleri dahil |
| Arayüz testleri (`pnpm test`) | 37/37 |
| `cargo fmt --check`, `cargo clippy -D warnings` | Temiz |
| Üretim kodunda `remove_file` / `remove_dir` | Yok |
| Gerçek uygulamada tara, seç, taşı, geri al | Geçti; dosya bayt bayt aynı döndü |
| Konsol hatası (CSP dahil) | Yok |
| 100.000 dosyalık klasör | 11,7 sn (geliştirme derlemesi); arayüz en fazla 33 ms duraklıyor |
| Üç diskin türlere göre ölçümü (toplam 1,8 TB, 440 GB dolu) | 23 sn; C: diskinde okunamayan 2,1 GB |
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

Görünüm, kullanıcının isteğiyle keyra-app ile aynı tasarım dilindedir (2026-12-17). Taşıma ve geri alma yeni arayüzde yeniden denendi.

![Temizlik](temizlik.png)
![Temizlik, koyu](temizlik-koyu.png)
![Ayarlar](ayarlar.png)
![Genel Bakış](genel-bakis.png)
