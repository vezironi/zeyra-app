# Ertelenen hataların düzeltilmesi

Kaynak: `docs/kararlar-ve-ertelenenler.md` ve Linux (WSL) doğrulaması. Kullanıcı: "şu ana kadar çıkıp
düzeltmediğimiz hataları düzeltelim, WSL'ye özgü olanlar dışında". Dal: `dev`. Her davranış değişikliği önce
testle (RED→GREEN); her grup ayrı commit.

## Grup 1 — Çöp ve güvenlik (önce)
- [ ] `real_trash` testinin ara sıra çökmesi (0xc0000005 / 0xc0000374): SystemTrash'te bellek hatası mı?
- [ ] Linux `/tmp` açık dosyaları taşımadan hemen önce de denetlenir.
- [ ] Geri yükleme kopya adındaki "(geri alınan)" eki arayüz dilinde.
- [ ] Ad çakışması penceresi dosya adlarını söyler; kopya olarak geri almadan sonra ilk turun sayıları korunur.
- [ ] Geçmiş, atlanan öğenin nedenini gösterir (kayıtta varsa).
- [ ] `core:default` yerine yalnızca kullanılan çekirdek izinleri.
- [ ] Pencere durumu "görünür" bayrağını saklamaz.

## Grup 2 — Toplamlar ve Akıllı Bakım
- [ ] "Yer açılabilir" ve özet, tarayıcı açık olduğu için engelli öğeleri saymaz; engelli Güvenli öğe "incele"ye girmez.
- [ ] Kopyalar varken alt satırdaki toplamlar başlıktaki toplamı tutar.
- [ ] Onay, Temizlik ekranındaki seçimin dikkate alınmadığını söyler.
- [ ] Durdurulan bakımdan sonra gelen dizin/kopya sonucu özeti yeniler; açılışta tarama kapalıyken dizin bitince özet dolar.
- [ ] Kopya ile Temizlik öğesi karşılaştırması doğrusal (yol kümesi).
- [ ] Özel npm/pip/cargo önbellek konumları (ortam değişkenleri) taranır.
- [ ] İki klasör seçme penceresi aynı anda açılamaz.

## Grup 3 — Başlangıç öğeleri ve Bilgisayar Sağlığı
- [ ] `.desktop` dosyasında satır sonu (CRLF) korunur; iki `[Desktop Entry]` varsa ilki değişir.
- [ ] Göreli `XDG_CONFIG_DIRS` ve göreli PATH girdileri süzülür.
- [ ] UTF-8 olmayan adlı öğeler açılıp kapatılamaz (yanlış yere işaret yazılmaz).
- [ ] Başlangıç klasöründeki klasör/junction'lar ve Run'ın adsız değeri listelenmez.
- [ ] `.Exe` gibi karışık harfli uzantılar birleşir.
- [ ] Ekrana dönüldüğünde ilk işlemci değeri "—".
- [ ] Aç/kapa isteği sürerken anahtar kilitli (çift tıklama uyarısı yok).
- [ ] Görev Yöneticisi tam yoluyla başlatılır.
- [ ] Zeyra'nın Run değeri başka bir exe'yi gösteriyorsa Ayarlar'da kapalı görünür.
- [ ] Linux `Exec=` satırı desktop-entry kurallarıyla kaçışlanır.
- [ ] Ayar değerleri sınırlanır: liste dışı eşikler en yakın değere, 255'i aşan yüzde ayarları sıfırlamaz.
- [ ] `windows_self_startup_roundtrip` başarısız olsa da test anahtarını siler.

## Grup 4 — Uygulamalar ve kalıntılar
- [ ] Linux: snap/flatpak okunamazsa yalnızca onlar eksik kalır; apt/dnf listesi görünür, kaldırma denetimi kaynağa göre.
- [ ] `removed-apps.json` geçici dosyayla yazılır.
- [ ] Ekran kapanırken süren denetim yeni yoklama başlatmaz.
- [ ] Tırnaksız yolda klasör adındaki ".exe" yanlış programı seçmez.
- [ ] dnf4 satır kaydırması, rpm çok sahipli dosyalar, dpkg yönlendirme satırları doğru ayrıştırılır.
- [ ] Belgeler içindeki kurulum klasörü kalıntı önerilmez.
- [ ] Aynı anda iki kaldırma çekirdekte de engellenir.

## Grup 5 — Koruma ve Gizlilik
- [ ] "Microsoft Defender Antivirus" ayrı satır olmaz.
- [ ] PowerShell çıktısı UTF-8.
- [ ] Taşıma sırasında tarayıcı açılırsa kalan profil dosyaları taşınmaz.
- [ ] Gizlilik taraması başarısızsa mesaj gösterilir.
- [ ] Onay başlığı satırları sayar.
- [ ] Linux'ta `GeckoMain` Firefox sayılır.

## Grup 6 — Simgeler ve Ana Sayfa
- [ ] Store ve Linux simgeleri 32 px'e küçültülür.
- [ ] Uygulama listesi yenilenince simge önbelleği de yenilenir.
- [ ] `.lnk` simgeleri için COM başlatılır.
- [ ] Ana Sayfa'daki aynı adlı bağlantılar ayrı adlar alır.
- [ ] Uygulamalar'dan kalıntı taşınınca bakım özeti yenilenir.
- [ ] "Henüz taranmadı" kartı açılışta yanıp sönmez; kalıntı araması yalnızca açılışta tarama açıksa.

## Grup 7 — Arayüz ayrıntıları (Paket A kalanları)
- [ ] "Yeniden kontrol et" süreyi sıfırlar.
- [ ] Karşılamadan sonra Ana Sayfa açılır.
- [ ] Bildirimin Esc'i açık pencere ya da metin kutusu varken çalışmaz; odak kaybolunca süre durmaz.
- [ ] Bildirim ve "Kaydedildi" her zaman duyurulur (kalıcı canlı bölge).
- [ ] Sidebar/useShortcuts döngüsel içe aktarması kalkar.
- [ ] Disk açıklamasındaki odaklanabilir öğeler adlı ve rollü.

## Hata olmayan, yapılmayanlar
- Geçmişi temizleme düğmesi (özellik).
- Şirket ilkesiyle küçültülen Geri Dönüşüm Kutusu kotası (kota zaten taşımadan önce denetleniyor; ilke okunmaz).
- Başka ekranın başlattığı disk gezisinin kopya aramasını başlatması (aynı dizin; yanlış sonuç vermez).
- Kaldırıcı çıkış kodu (Windows kaldırıcılarında güvenilmez; "Beklemeyi bırak" var).
- Ayarlar etiketlerinin denetimlere bağlanması (denetimlerin kendi erişilebilir adı var).
