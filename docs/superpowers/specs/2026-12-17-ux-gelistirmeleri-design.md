# UX geliştirmeleri — tasarım

Tarih: 2026-12-17. Kullanıcı 13 maddelik öneri listesinin hepsini istedi ("hepsi mantıklı yapalım").
Tepsi için kararı: pencere kapatılınca Zeyra tepsiye iner; Ayarlar'da bir anahtarla değiştirilebilir,
varsayılanı açık.

## Amaç

Zeyra'nın her gün kullanılan ekranları daha güven veren, daha az bekleten ve klavyeyle de
kullanılabilen bir hâle gelsin. Yeni araç eklenmiyor; var olan akışlar cilalanıyor.

Hedef dışı: yeni temizlik türleri, görünüm dilinin değişmesi, uzaktan bildirim/telemetri.
Anti-hedef: gösterişli animasyonlar, sürekli araya giren bildirimler, kullanıcıya sormadan
silme. Tepsi uyarısı bir disk için eşik altına düşünce **bir kez** gelir.

## Yaklaşımlar

- **İki paket (seçilen):** A arayüz ağırlıklı (madde 1–10), B sistemle konuşan özellikler
  (11–13: önizleme, tepsi, tanıtım). A tek başına kullanılabilir; B, A'nın bildirim ve iskelet
  parçalarını kullanır.
- Tek büyük paket: inceleme ve geri dönüş zorlaşır, reddedildi.
- Madde madde ayrı işler: ortak parçalar (iskelet, bildirim) her seferinde yeniden ele alınır,
  reddedildi.

## Paket A

1. **Geri al bildirimi.** Uygulama düzeyinde tek bir bildirim alanı (alt orta). Herhangi bir
   çöpe taşıma başarıyla bitince (Temizlik, Büyük Dosyalar, Kopyalar, Kalıntılar, Gizlilik,
   Akıllı Bakım) "4,2 GB çöpe taşındı" + **Geri al** + kapat. 8 sn sonra kaybolur; fare
   üstündeyken ya da odaktayken süre durur. Yeni bildirim eskisinin yerini alır. Geri al,
   var olan `restore(op, "skip")` ile çalışır; sonuç bildirimde yazar, bir kısmı geri
   gelemediyse "Geçmiş'te gör" bağlantısı çıkar. Ekran değişse de bildirim kalır.
   Sayfadaki mevcut sonuç kutusu yerinde kalır.
2. **İskeletler.** Uygulamalar'daki iskelet ortak bir `Skeleton` bileşenine taşınır; Bilgisayar
   Sağlığı (programlar, başlangıç öğeleri), Koruma (güvenlik durumu), Ana Sayfa kartları ve
   Geçmiş yüklenirken aynı dil kullanılır. Dönen simge yalnızca düğme içinde kalır.
3. **Disk okuma ilerlemesi.** Çekirdek disk gezisinde en fazla saniyede 4 kez
   `index://progress { files, bytes }` yayar. Disk Haritası ve Akıllı Bakım "128.400 dosya ·
   212 GB okundu" yazar ve dolu alana göre bir çubuk gösterir (okunan / kullanılan alan, en
   çok %99; bitince tamamlanır).
4. **Kaldırma bekleyişi.** Kaldırıcı açıkken geçen süre (0:42) ve **Beklemeyi bırak** düğmesi.
   Bırakınca yoklama durur, "hâlâ kurulu görünüyor · Yeniden denetle" durumuna geçilir.
5. **Kenar çubuğu rozetleri.** Uygulamalar: kalıntı sayısı (bulunduysa). Koruma: uyarı ya da
   sorun varsa renkli nokta. Temizlik'teki boyut rozeti aynı kalır.
6. **Boş durumlar.** Henüz tarama yapılmamışsa Ana Sayfa ve Akıllı Bakım "—" yerine
   "Henüz taranmadı" + **Şimdi tara** gösterir.
7. **Ayarlar geri bildirimi.** Kaydedilen her ayardan sonra başlığın yanında 1,5 sn "Kaydedildi".
   Bilgisayarla başlama anahtarı hata verirse hata yazılır ve gerçek durum yeniden okunur;
   istek sürerken anahtar kilitlenir.
8. **Hatırlama.** Son açık ekran (WebView yerel depolaması) ve pencere boyutu/konumu
   (`tauri-plugin-window-state`) hatırlanır. Ekran ekranlar arasında yoksa Ana Sayfa açılır.
9. **Klavye.** `Ctrl+F` sayfadaki aramaya gider; `Esc` açık pencereyi/bildirimi kapatır;
   `Ctrl+1…9` kenar çubuğu sırasıyla ekranlara, `Ctrl+,` Ayarlar'a gider. Kısayollar kenar
   çubuğu öğelerinin ipucunda yazar. Odak halkaları her denetimde görünür.
10. **Disk ipucu.** Açıklama listesindeki öğeler klavyeyle odaklanır ve ipucunu açar; ipucu
    kenarlarda taşmaz; pencere boyutu ya da veri değişince yer güncellenir; tür kaybolursa
    soluklaşma kalkar.

## Paket B

11. **Önizleme (Büyük Dosyalar, Kopyalar).** Satıra tıklayınca sağda bir ayrıntı paneli:
    küçük resim, tam yol, boyut, değiştirilme tarihi, tür, **Klasörde göster**, **Çöpe taşı**.
    Küçük resmi çekirdek verir (Windows: kabuk küçük resmi — resim, video, belge; Linux:
    freedesktop küçük resim önbelleği), yoksa dosya türü simgesi. Dosyanın kendisi arayüze
    açılmaz; yalnızca tarama kimliğiyle bilinen dosyalar sorulabilir.
12. **Tepsi ve uyarı.** Zeyra tepside simgeyle durur (menü: Aç, Akıllı Bakım'ı başlat, Çık).
    Ayarlar > Başlangıç'a "Kapatınca tepside çalışsın" anahtarı (varsayılan açık); kapalıysa
    çarpı programı kapatır. Tepsideyken saatte bir disklerin boş yerine bakılır; ayarlardaki
    eşiğin altına düşen disk için bir kez sistem bildirimi gelir, eşiğin 2 puan üstüne çıkana
    kadar tekrar gelmez. Bildirime tıklamak Zeyra'yı açar.
13. **Tanıtım.** Mevcut karşılama ekranına ikinci adım: araç grupları (Akıllı Bakım, Temizlik,
    Bilgisayar) birer cümleyle. Yalnızca ilk açılışta görünür; atlanabilir.

## Kısıtlar

- Türkçe ve İngilizce metinler birlikte eklenir; denetimler özel (yerel görünümlü değil);
  keyra-app görsel dili; yan yana kartlar aynı yükseklikte.
- Hareketler `prefers-reduced-motion` ile durur.
- Silme yine tek kapıdan (`Engine::clean`) ve çöpe; tepsi hiçbir şeyi kendiliğinden silmez.
- Her madde test önce yazılarak (RED→GREEN) yapılır; gerçek uygulamada ekran görüntüsüyle
  doğrulanır.

## Yapana kalanlar

Bileşen ve dosya adları, bildirim süresinin ince ayarı, iskelet satır sayıları, ilerleme
olayının tam sıklığı (sınır: saniyede 4).

## Benim verdiğim kararlar (düzeltilebilir)

- Bildirim 8 sn, tek seferde bir tane.
- Rozetler yalnızca Uygulamalar ve Koruma'ya.
- Son ekran ayar dosyasına değil WebView depolamasına yazılır.
- Disk ilerlemesi yüzde yerine "okunan / kullanılan alan" ile, en çok %99.
- Tepside saatte bir denetim; bildirim disk başına bir kez.
