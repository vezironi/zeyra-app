# Uygulamalar doğrulaması

Tarih: 2026-12-17 · Windows 11 Pro · paket 4

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri | 249/249 |
| Arayüz testleri | 81/81 |
| Liste, Windows'un sayımıyla | Kaldırma kayıtları 68 = 68; Store 52 = 52 (PowerShell `Get-ItemProperty` / `Get-AppxPackage`, aynı kurallarla) |
| Gerçek uygulamada uçtan uca | Sahte "Zeyra Deneme" uygulaması: kaldırıldı, kayıt gidince "kaldırıldı" dendi, `AppData\Local\Zeyra Deneme` seçilmemiş kalıntı olarak listelendi, çöpe taşındı, geri alındı. Sonra kayıt, klasör ve `removed-apps.json` silindi. |
| Gerçek uygulamalar | Okundu, hiçbiri kaldırılmadı |

Doğrulama sırasında bulunan iki hata düzeltildi: Windows'la gelen Haberler, To Do, Telefon Bağlantısı gibi uygulamalar "stub" işareti yüzünden gizleniyordu; 3. pakette eklenen bir CSS kuralı Büyük Dosyalar, Kopyalar ve Uygulamalar listelerini sayfadan taşırıyordu.

Bağımsız denetim kritik sorun bulmadı (kabuk yok, MSI her zaman `/x`). Yedi önemli bulgu testle yeniden üretilip düzeltildi:

1. apt'ta `required`/`important` öncelikli paketler engellenmiyordu.
2. "Göreli program yalnızca System32'den" kuralı `..\` ile aşılabiliyordu.
3. Kaldırıcı açıkken ekrandan çıkılırsa kaldırma hatırlanmıyordu.
4. Okunamayan liste, kurulu uygulamayı kaldırılmış gösterebiliyordu.
5. Hâlâ kurulu veya yeniden kurulmuş uygulamanın klasörü kalıntı diye önerilebiliyordu.
6. Akıllı Bakım, kalıntının içindeki Temizlik öğelerini iki kez sayıyordu.
7. Kalıntılar, kaldırıcı dosyaları silmeyi bitirmeden aranıyordu.

![Uygulamalar](uygulamalar.png)

## Bilinen sınırlar

- Linux'ta çalıştırılmadı; apt, dnf, Flatpak ve Snap kodu örnek komut çıktılarıyla test edildi. `dnf remove --assumeno`'nun yönetici olmadan çalışıp çalışmadığı Fedora'da denenmeli.
- Kaldırılamayan "Uygulama Yükleyicisi" listede görünür; kaldırma Windows'un hatasıyla biter.
- Gerçek Geri Dönüşüm Kutusu testleri bugün yavaştı (geri alma öğe başına ~44 sn, değişiklikten önce de) ve 4 çalıştırmadan birinde bellek erişim hatasıyla çöktü; değişiklikten önceki commit'te 3 çalıştırmada çökmedi. Çöp kitaplığından geldiği düşünülüyor, ayrıca incelenmeli.
