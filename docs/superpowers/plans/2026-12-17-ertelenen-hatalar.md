# Ertelenen hataların düzeltilmesi

Kaynak: `docs/kararlar-ve-ertelenenler.md` ve Linux (WSL) doğrulaması. Kullanıcı: "şu ana kadar çıkıp
düzeltmediğimiz hataları düzeltelim, WSL'ye özgü olanlar dışında". Dal: `dev`. Her davranış değişikliği önce
testle (RED→GREEN); her grup ayrı commit.

## Grup 1 — Çöp ve güvenlik (önce)
- [x] `real_trash` testinin ara sıra çökmesi (0xc0000005 / 0xc0000374): SystemTrash'te bellek hatası mı?
- [x] Linux `/tmp` açık dosyaları taşımadan hemen önce de denetlenir.
- [x] Geri yükleme kopya adındaki "(geri alınan)" eki arayüz dilinde.
- [x] Ad çakışması penceresi dosya adlarını söyler; kopya olarak geri almadan sonra ilk turun sayıları korunur.
- [x] Geçmiş, atlanan öğenin nedenini gösterir (kayıtta varsa).
- [x] `core:default` yerine yalnızca kullanılan çekirdek izinleri.
- [x] Pencere durumu "görünür" bayrağını saklamaz.

## Grup 2 — Toplamlar ve Akıllı Bakım
- [x] "Yer açılabilir" ve özet, tarayıcı açık olduğu için engelli öğeleri saymaz; engelli Güvenli öğe "incele"ye girmez.
- [x] Kopyalar varken alt satırdaki toplamlar başlıktaki toplamı tutar.
- [x] Onay, Temizlik ekranındaki seçimin dikkate alınmadığını söyler.
- [x] Durdurulan bakımdan sonra gelen dizin/kopya sonucu özeti yeniler; açılışta tarama kapalıyken dizin bitince özet dolar.
- [x] Kopya ile Temizlik öğesi karşılaştırması doğrusal (yol kümesi).
- [x] Özel npm/pip/cargo önbellek konumları (ortam değişkenleri) taranır.
- [x] İki klasör seçme penceresi aynı anda açılamaz.

## Grup 3 — Başlangıç öğeleri ve Bilgisayar Sağlığı
- [x] `.desktop` dosyasında satır sonu (CRLF) korunur; iki `[Desktop Entry]` varsa ilki değişir.
- [x] Göreli `XDG_CONFIG_DIRS` ve göreli PATH girdileri süzülür.
- [x] UTF-8 olmayan adlı öğeler açılıp kapatılamaz (yanlış yere işaret yazılmaz).
- [x] Başlangıç klasöründeki klasör/junction'lar ve Run'ın adsız değeri listelenmez.
- [x] `.Exe` gibi karışık harfli uzantılar birleşir.
- [x] Ekrana dönüldüğünde ilk işlemci değeri "—".
- [x] Aç/kapa isteği sürerken anahtar kilitli (çift tıklama uyarısı yok).
- [x] Görev Yöneticisi tam yoluyla başlatılır.
- [x] Zeyra'nın Run değeri başka bir exe'yi gösteriyorsa Ayarlar'da kapalı görünür.
- [x] Linux `Exec=` satırı desktop-entry kurallarıyla kaçışlanır.
- [x] Ayar değerleri sınırlanır: liste dışı eşikler en yakın değere, 255'i aşan yüzde ayarları sıfırlamaz.
- [x] `windows_self_startup_roundtrip` başarısız olsa da test anahtarını siler.

## Grup 4 — Uygulamalar ve kalıntılar
- [x] Linux: snap/flatpak okunamazsa yalnızca onlar eksik kalır; apt/dnf listesi görünür, kaldırma denetimi kaynağa göre.
- [x] `removed-apps.json` geçici dosyayla yazılır.
- [x] Ekran kapanırken süren denetim yeni yoklama başlatmaz.
- [x] Tırnaksız yolda klasör adındaki ".exe" yanlış programı seçmez.
- [x] dnf4 satır kaydırması, rpm çok sahipli dosyalar, dpkg yönlendirme satırları doğru ayrıştırılır.
- [x] Belgeler içindeki kurulum klasörü kalıntı önerilmez.
- [x] Aynı anda iki kaldırma çekirdekte de engellenir.

## Grup 5 — Koruma ve Gizlilik
- [x] "Microsoft Defender Antivirus" ayrı satır olmaz.
- [x] PowerShell çıktısı UTF-8.
- [x] Taşıma sırasında tarayıcı açılırsa: her dosyadan önce zaten yeniden soruluyor; kalanlar taşınmaz. Taşınmışları kendiliğinden geri almak yapılmadı (aşağıda).
- [x] Gizlilik taraması başarısızsa mesaj gösterilir.
- [x] Onay başlığı satırları sayar.
- [x] Linux'ta `GeckoMain` Firefox sayılır.

## Grup 6 — Simgeler ve Ana Sayfa
- [x] Store ve Linux simgeleri 32 px'e küçültülür.
- [x] Uygulama listesi yenilenince simge önbelleği de yenilenir.
- [x] `.lnk` simgeleri: COM başlatılmamış iş parçacığında da çiziliyor (test eklendi; kod değişmedi, hata yoktu).
- [x] Ana Sayfa'daki aynı adlı bağlantılar ayrı adlar alır.
- [x] Uygulamalar'dan kalıntı taşınınca bakım özeti yenilenir.
- [x] "Henüz taranmadı" kartı açılışta yanıp sönmez; kalıntı araması yalnızca açılışta tarama açıksa.

## Grup 7 — Arayüz ayrıntıları (Paket A kalanları)
- [x] "Yeniden kontrol et" süreyi sıfırlar.
- [x] Karşılamadan sonra Ana Sayfa açılır.
- [x] Bildirimin Esc'i açık pencere ya da metin kutusu varken çalışmaz; odak kaybolunca süre durmaz.
- [x] Bildirim ve "Kaydedildi" her zaman duyurulur (kalıcı canlı bölge).
- [x] Sidebar/useShortcuts döngüsel içe aktarması kalkar.
- [x] Disk açıklamasındaki odaklanabilir öğeler adlı ve rollü.

## Hata olmayan, yapılmayanlar
- Geçmişi temizleme düğmesi (özellik).
- Şirket ilkesiyle küçültülen Geri Dönüşüm Kutusu kotası (kota zaten taşımadan önce denetleniyor; ilke okunmaz).
- Başka ekranın başlattığı disk gezisinin kopya aramasını başlatması (aynı dizin; yanlış sonuç vermez).
- Kaldırıcı çıkış kodu (Windows kaldırıcılarında güvenilmez; "Beklemeyi bırak" var).
- Ayarlar etiketlerinin denetimlere bağlanması (denetimlerin kendi erişilebilir adı var).
- Taşıma sırasında tarayıcı açılırsa o ana kadar taşınmış profil dosyalarını kendiliğinden geri almak: tarayıcı
  her dosyadan önce yeniden soruluyor, pencere milisaniyeler; geri alma Geçmiş'ten yapılabiliyor.

## Sonuç (2026-12-17)
Bağımsız inceleme sonrası düzeltmelerle: çekirdek Windows 328/328 (+1 sonradan eklenen), Linux (WSL) 289/289;
arayüz 189/189 (Windows ve Linux); clippy ve biçim iki sistemde de temiz. İncelemenin bulduğu iki önemli yan etki
(Linux apt önbelleğinin "tarayıcı yüzünden bekliyor" sayılması, başlık çubuğuna çift tıklamanın büyütmemesi) ve
on küçük bulgunun hepsi düzeltildi.
`real_trash` çökmesi: süreç genelinde tek çöp işçisiyle 15 çalıştırmada 0 çökme (önce 6'da 1).
