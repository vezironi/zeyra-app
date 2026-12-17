# Ana Sayfa ve uygulama simgeleri: tasarım

2026-12-17 · ana belge: `2026-12-16-zeyra-design.md` (bölüm 6 geçerlidir) · taslak: `docs/tasarim/ana-sayfa.png`

## İstek [K]

Kullanıcı yeni bir ana sayfa istedi: bütün sayfaların önemli bilgilerinden oluşan bir ızgara. Akıllı Bakım kendi sayfası olarak kalır. Uygulamalar ve Başlangıç öğeleri listelerinde uygulama simgeleri görünür. Taslak 2026-12-17de onaylandı.

## Ana Sayfa

- **Menü:** En üstte "Ana Sayfa", açılışta gösterilen sayfa. Akıllı Bakım hemen altında kalır.
- **Üst sıra:** Dört sayı kutusu. Her biri tıklanınca ilgili sayfaya gider:
  - Yer açılabilir (alt satırda güvenli kısım) → Akıllı Bakım.
  - Bellek (kullanılan, toplamın yüzdesi) → Bilgisayar Sağlığı.
  - Güvenlik (Korunuyor / Uyarı var / Sorun var, uyarı sayısı) → Koruma ve Gizlilik.
  - Açılışta başlayan (açık öğe sayısı, toplamdan) → Bilgisayar Sağlığı.
- **Uyarı satırları:** Yalnızca gerçek bir durum varsa gösterilir. Her satır ilgili sayfaya bağlantı verir.
  - Güvenlikte uyarı veya sorun.
  - Bir diskte %10'dan az boş yer.
  - Kaldırılan uygulamaların kalıntıları.
- **Kartlar:** Her kartın başlığındaki bağlantı ilgili sayfaya götürür. Kullanıcı 2026-12-17de düzeni dengesiz buldu [K]: Diskler ve Son taşıma tam genişlikte; yan yana kartlar (Çok kaynak kullananlar | Uygulamalar: 5'er satır, Temizlik | Dosyalar: 3'er satır) eşit yükseklikte ve aynı satır yapısında; uzun adlar tek satırda kısaltılır.
  - **Diskler:** Akıllı Bakım'daki disk görünümünün aynısı (kullanıcı 2026-12-17de istedi [K]): ad, boş yer, tür çubuğu, tür açıklamaları, açılabilir yer; ad Disk Haritası'nı açar.
  - **Çok kaynak kullananlar:** İlk 5 program, simgeleriyle.
  - **Temizlik:** Kategoriler ve boyutları.
  - **Dosyalar:** Büyük dosyalar, kopyalar ve kalıntılar. Bilinmiyorsa "Aranmadı" yazar.
  - **Uygulamalar:** Toplam sayı ve boyuta göre en büyük 5 uygulama, simgeleriyle.
  - **Son taşıma:** Geri alma düğmesiyle.
- **Ana sayfada yapılmayanlar:**
  - Ana sayfadan hiçbir şey taşınmaz ya da silinmez. Tek istisna, Son taşıma kartındaki mevcut "Geri al" düğmesi.
  - Ağır işler kendiliğinden başlamaz: disk gezisi ve kopya araması yalnızca kendi sayfalarından başlar. Ana sayfa yalnızca hafif okumaları kendisi yapar.

## Uygulama simgeleri

- **Nerede:** Uygulamalar listesi, Başlangıç öğeleri, Çok kaynak kullananlar ve Ana Sayfa kartları.
- **Kaynaklar:**
  - **Windows:** Kurulum kaydındaki `DisplayIcon` ("yol,sıra") ya da programın `.exe`'si, `.ico` ve `.lnk` dosyaları. Store uygulamaları için paketin logo dosyası.
  - **Linux:** `.desktop` dosyasındaki `Icon=`, simge temasından (hicolor ve pixmaps) bulunur.
- **Simge yoksa:** Bulunamazsa bugünkü renkli kare kalır.
- **Güvenlik:** Arayüz yol göndermez, öğe kimliği gönderir. Simgenin yolunu çekirdek kendi listesinden bulur ve yalnızca okur (kural 5'in ruhu).

## Değerlendirilen yaklaşımlar

1. **Ana sayfa bütün taramaları kendiliğinden başlatır:** Her şeyi doldurur ama açılışı ağırlaştırır. Elendi.
2. **Hafif okumalar ve mevcut sonuçlar; bilinmeyen kutular "Aranmadı" der (seçilen).**

## Yapımcıya bırakılanlar [Ö]

- Simge boyutu (32 px, PNG veri adresi olarak).
- Simge önbelleği.
- Kart yükseklikleri.
