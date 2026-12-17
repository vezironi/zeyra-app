# Koruma ve Gizlilik: tasarım

2026-12-17 · paket 5 · ana belge: `2026-12-16-zeyra-design.md` (6 ve 11 geçerlidir)

## Amaç

Bilgisayarın korunup korunmadığını bir bakışta görmek ve tarayıcı izlerini tek yerden, geri alınabilir biçimde silmek. Kullanıcı 2026-12-17de aşağıdaki tasarıma "tamam" dedi [K].

## Güvenlik durumu (yalnızca okunur)

- **Windows, okunanlar** (yönetici izni gerekmez):
  - Defender gerçek zamanlı koruması açık mı,
  - virüs tanımlarının yaşı (gün),
  - Windows Güvenlik Merkezi'ne kayıtlı başka virüs programları ve açık/güncel durumları,
  - güvenlik duvarının Etki alanı, Özel ve Ortak profillerdeki durumu.
- **Linux:** ufw veya firewalld etkin mi (`systemctl is-active`). Virüs koruması satırı gösterilmez.
- **Görünüm:** Her durum bir satırdır: iyi, uyarı (ör. tanımlar 7 günden eski) ya da sorun (kapalı). Sorun veya uyarı varsa "Windows Güvenlik'i aç" bağlantısı çıkar.
- **Sınır:** Zeyra hiçbir güvenlik ayarını değiştirmez.

## Gizlilik (tarayıcı izleri)

- **Tarayıcılar:** Temizlik'tekilerle aynı: Chrome, Edge, Brave, Firefox. Her profil ayrı listelenir.
- **Chrome, Edge, Brave:**
  - Geçmiş: `History`, `History-journal`, `Visited Links`.
  - Çerezler: `Network\Cookies`, `Network\Cookies-journal` ve eski konumdaki `Cookies`, `Cookies-journal`.
- **Firefox:**
  - Yalnızca çerezler: `cookies.sqlite`, `cookies.sqlite-wal`, `cookies.sqlite-shm`.
  - Geçmiş bu sürümde sunulmaz, çünkü yer imleriyle aynı dosyadadır (`places.sqlite`).
- **Hiç dokunulmayanlar:** Parolalar (`Login Data`, `logins.json`, `key4.db`), yer imleri, otomatik doldurma, uzantılar, oturum ve diğer bütün dosyalar.
- **Sınıf ve seçim:** Öğeler İncele sınıfındadır ve hiçbiri önceden seçilmez.
- **Açık tarayıcı:** Tarayıcı açıksa o tarayıcının satırları seçilemez ve "Önce Chrome'u kapat" der. Taşımadan hemen önce yeniden denetlenir.
- **Taşıma:** Mevcut motorla çöpe taşınır ve geri alınabilir.
- **Onay:** Pencerede öğe sayısı ve boyut yazar. Çerez seçiliyse "Bütün sitelerden çıkış yapılır" da yazar.
- **Akıllı Bakım:** Gizlilik öğeleri özete girmez. Yer açmak için değil, iz silmek içindir.

## Değerlendirilen yaklaşımlar

1. **Dosyaları çöpe taşımak (seçilen):** Basit, geri alınabilir ve mevcut silme motoruyla aynı güvenceleri taşır. Bedeli: çerezler hep birlikte gider, bütün sitelerden çıkış yapılır.
2. **Veritabanının içinden site site silmek:** Oturumlar korunur, ama yazma geri alınamaz ve tarayıcı biçimleri değiştikçe bozulabilir. Bu sürümde yok.
3. **Firefox geçmişini veritabanından silmek:** Yer imlerini riske atar ve geri alınamaz. Bu sürümde yok.

## Yapımcıya bırakılanlar [Ö]

- Güvenlik bilgisinin nasıl okunacağı (sabit içerikli PowerShell komutu ya da COM).
- Uyarı eşiği: 7 gün önerilir.
- Ekran düzeni (keyra-app dili).
- Menüdeki yer: Uygulamalar'ın altı önerilir.
