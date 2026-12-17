# Yeni ayarlar ve gruplu kenar çubuğu doğrulaması

Tarih: 2026-12-17 · Windows 11 Pro

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri | 295/295 |
| Arayüz testleri | 108/108 |
| Eski ayar dosyası | Yeni alanlar varsayılanla (100 MB, açılışta tarama açık, %10, 7 gün) açılıyor; eski ayarlar korunuyor |
| Bilgisayarla başlama, gerçek kayıt | Açınca yalnızca `HKCU\...\Run\Zeyra` yazıldı (tırnaklı tam yol); kapatınca yalnızca o silindi, diğer 10 başlangıç kaydı değişmedi; son durum kapalı |
| Açılışta tarama kapalı | Hiçbir tarama kendiliğinden başlamıyor; "Bakımı başlat" çalışıyor (test) |

Kenar çubuğu üç başlık altında: Genel, Temizlik, Bilgisayar; Geçmiş ve Ayarlar altta.

![Ayarlar](ayarlar-yeni.png)
![Kenar çubuğu](kenar-cubugu.png)
