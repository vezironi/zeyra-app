# UX Paket A — doğrulama (2026-12-17)

Gerçek uygulama (Windows 11, geliştirme sürümü, WebView2 uzaktan hata ayıklama) ile:

- **Rozetler:** Ana Sayfa'da güvenlik "Uyarı var" (Kaspersky kapalı); Koruma ve Gizlilik'in yanında turuncu nokta. — `ux-rozet.png`
- **Kısayollar:** kenar çubuğu düğmelerinin ipucu `Ctrl+1…9`, Ayarlar `Ctrl+,`; `Ctrl+7` Bilgisayar Sağlığı'nı, `Ctrl+6` Disk Haritası'nı, `Ctrl+,` Ayarlar'ı açtı.
- **Disk okuma ilerlemesi:** Disk Haritası > Yeniden tara: "1.034.704 dosya · 218,2 GB okundu" ve dolan çubuk. — `ux-disk-ilerleme.png`
- **Kaydedildi:** "Açılışta tara" değişince başlığın yanında yeşil "Kaydedildi"; ayar sonra eski hâline döndürüldü. — `ux-kaydedildi.png`
- **Pencere durumu:** pencere kapatma düğmesiyle kapatılınca `%APPDATA%\app.zeyra.desktop\.window-state.json` yazıldı (1240×840, konum saklı).
- **İskelet:** Uygulamalar'da daha önce görüldü (`uygulamalar-iskelet.png`); Sağlık sayfası bu makinede iskelet görünemeyecek kadar hızlı yüklendi, testlerle doğrulandı.
- **Geri al bildirimi:** gerçek dosya taşımamak için gerçek uygulamada denenmedi; bileşen ve akış testleriyle (Büyük Dosyalar, Temizlik) doğrulandı.

Testler: arayüz 147/147, çekirdek 300/300, `tsc` ve clippy temiz.
