<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" height="96" alt="Zeyra simgesi">
</p>

<h1 align="center">Zeyra</h1>

<p align="center">
  Windows ve Linux için bilgisayar bakımı: yer aç, bilgisayarını tanı, gereksizi güvenle kaldır.
</p>

<p align="center">
  <img src="docs/dogrulama/ana-sayfa.png" width="820" alt="Zeyra Ana Sayfa">
</p>

---

## Ne yapar

| Araç | Ne işe yarar |
|---|---|
| **Ana Sayfa** | Diskler, bellek, güvenlik ve uyarılar tek bakışta. |
| **Akıllı Bakım** | Önbellekleri, diskleri ve kopyaları tek düğmeyle tarar; güvenli olanları tek onayla çöpe taşır. |
| **Temizlik** | Uygulama ve tarayıcı önbellekleri, geçici dosyalar, paket önbellekleri (npm, pip, cargo, apt/dnf), proje artıkları. |
| **Büyük Dosyalar** | Diske göre ayrılmış büyük dosya listesi; tür ve boyut süzgeci. |
| **Kopyalar** | İçeriği birebir aynı dosyalar; hangisinin kalacağını sen seçersin. |
| **Disk Haritası** | Klasörlerin ne kadar yer kapladığını kutu haritası olarak gösterir. |
| **Bilgisayar Sağlığı** | Bellek, işlemci, en çok kaynak kullanan programlar ve başlangıç öğeleri (aç/kapat). |
| **Uygulamalar** | Kurulu uygulamalar; uygulamanın kendi kaldırıcısıyla kaldırma ve ardından kalan klasörler. |
| **Koruma ve Gizlilik** | Virüs koruması ve güvenlik duvarı durumu (yalnızca okur); tarayıcı geçmişi ve çerezleri. |
| **Geçmiş** | Zeyra'nın taşıdığı her şey ve geri alma. |

Arayüz Türkçe ve İngilizce; açık, koyu ve sistemle aynı tema.

## Güvenlik ilkeleri

- **Hiçbir şey kalıcı silinmez.** Her şey Geri Dönüşüm Kutusu'na (Linux'ta Çöp'e) gider; Geçmiş'ten geri alınır.
- **Sormadan hiçbir şey taşınmaz.** Tarama yalnızca okur; taşımadan önce ne gideceği ve hangi diskte olduğu söylenir.
- **Sistem dosyalarına, kişisel klasörlerin kendisine ve `.ssh` gibi gizli yerlere dokunulmaz.**
- **Açık programın dosyası taşınmaz.** Tarayıcı açıksa geçmişi ve çerezleri beklenir.
- **Dokunulmayacak klasörler:** Ayarlar'dan eklediğin klasör (ör. yedek diskin) hiçbir araçta taşınmaz.
- **Uygulama kaldırma** uygulamanın kendi kaldırıcısıyla yapılır ve geri alınamaz; Zeyra önce sorar.

## İndir ve kur

Sürümler [GitHub Releases](https://github.com/vezironi/zeyra-app/releases) sayfasında.

| Sistem | Dosya |
|---|---|
| Windows 10 / 11 | `Zeyra_x.y.z_x64-setup.exe` |
| Ubuntu, Debian | `Zeyra_x.y.z_amd64.deb` |
| Fedora, openSUSE | `Zeyra-x.y.z-1.x86_64.rpm` |
| Diğer Linux | `Zeyra_x.y.z_amd64.AppImage` |

Kurulumdan sonra Zeyra ilk açılışta ne yapıp ne yapmadığını anlatır.

## Sık sorulanlar

**Zeyra bir şeyi yanlışlıkla silerse?**
Silmez; taşır. Geçmiş ekranından ya da taşımadan hemen sonra çıkan bildirimdeki **Geri al** ile geri getirirsin.

**Yedek diskimdeki dosyalar?**
Büyük Dosyalar ve Kopyalar diskleri ayrı gösterir; ana disk dışındaki bir dosya seçildiğinde onayda ayrıca söylenir.
Tamamen korumak için diski Ayarlar > Dokunulmayacak klasörler'e ekle.

**Kaldırdığım uygulamanın klasörleri neden hemen görünmüyor?**
Kaldırıcı işini bitirsin diye birkaç saniye beklenir; kalanlar sonra İncele olarak önerilir.

## Destek

Zeyra ücretsiz. Beğendiysen bir kahve ısmarlayabilirsin: [buymeacoffee.com/vezironidev](https://buymeacoffee.com/vezironidev)

Hata ve öneriler için: [Issues](https://github.com/vezironi/zeyra-app/issues)
