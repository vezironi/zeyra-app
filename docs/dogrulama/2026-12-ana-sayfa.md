# Ana Sayfa ve simgeler doğrulaması

Tarih: 2026-12-17 · Windows 11 Pro

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri | 290/290 |
| Arayüz testleri | 101/101 |
| Uygulamalar listesinde simge | 120 uygulamanın 102'si gerçek simgesiyle; kalanında harfli kare |
| Programlar ve başlangıç öğeleri | Çok kaynak kullananların hepsi, başlangıç öğelerinin 10/13'ü simgeli |
| Ana Sayfa | Gerçek verilerle dolu; disk gezisi ve kopya araması başlatmıyor; bilinmeyen değerler "—" veya "Aranmadı" |

Doğrulamada bulunup düzeltilenler:
- Store'un beyaz çizimli (gri tonlu) logoları beyaz zeminde görünmüyordu; renkli karoya oturtuldu.
- Kayıttaki simge yolu eskiyse (Discord) kurulum klasöründeki `app.ico` veya programa geçiliyor.
- Harfli simge satırda uzuyordu.
- Kullanıcının isteğiyle ızgara dengelendi: yan yana kartlar eşit yükseklikte ve aynı satır yapısında; disk çubukları iki kat kalın.

Bağımsız denetim kritik sorun bulmadı (simge isteği yalnızca çekirdeğin kendi listesindeki dosyaları okur). Önemli bulgular testle yeniden üretilip düzeltildi:
1. Ölçekli ekranlarda (%125, %150) simgeler kırpılıyordu; artık gerçek boyutta okunup 32 px'e küçültülüyor.
2. İstek sürerken sayfa yeniden çizilirse simgeler hiç görünmüyordu; başarısız istek yeniden denenmiyordu.
3. Store logo adresinde `%`'den sonra Türkçe karakter gelirse uygulama listesi çöküyordu.
4. Ağ yolundaki (`\\sunucu\...`) bir simge listeyi dondurabiliyor ve o sunucuya kimlik doğrulama denemesi gönderiyordu; ağ yolları artık hiç okunmuyor.

![Ana Sayfa](ana-sayfa.png)
![Uygulama simgeleri](uygulama-simgeleri.png)
