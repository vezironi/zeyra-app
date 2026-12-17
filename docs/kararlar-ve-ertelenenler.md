# Uygulama sırasında alınan kararlar ve ertelenen işler

2026-12-17 · çekirdek ve Temizlik planı

## Plandan ayrılan kararlar

| Karar | Neden | Bedeli |
|---|---|---|
| Hard link, bütün adları silinen ağacın içindeyse yer açmış sayılır | pnpm klasörleri olduğundan büyük görünürdü | Boyut beklenenden küçük çıkabilir |
| Windows'ta hard link yalnızca 64 KB ve üstü dosyalarda aranır | Her dosyayı açmak taramayı yavaşlatır | Çok küçük bir fazla gösterim |
| `.ssh` ve `.gnupg` bütün araçlara kapalı | Daha güvenli | Yok |
| Klasör tarihleri değişiklik denetimine girmez | Windows bunları gecikmeli listeler | Yalnızca boş alt klasör eklenirse fark edilmez |
| Rust `target` klasöründe cargo izi aranır | Kullanıcının kendi "target" klasörü olabilir | Çok eski derleme çıktıları listelenmez |
| `node_modules` noktalı klasörlerde, AppData'da ve `resources/app` içinde aranmaz | Kurulu programlar bozulurdu | Oradaki gerçek projeler için klasör ayrıca eklenmeli |
| Adı temp/tmp olmayan `%TEMP%` ve bellekteki `/tmp` taranmaz | Kişisel dosya içerebilir | Kategori orada görünmez |
| Çöp okunamıyorsa hiçbir şey taşınmaz | Geri alma çalışmazdı | Çöpteki tek bir bozuk adlı öğe temizliği durdurur |
| Yalnızca bulutta duran dosya içeren öğe gizlenir | Taşımanın indirme başlatıp başlatmadığı denenmedi | Bir kısım alan önerilmez |
| Snap Firefox önbelleği eklendi | Ubuntu'nun varsayılan Firefox'u | Yok |
| Düğme adı "Temizle" yerine "Çöpe taşı" | Kullanıcı onayladı | Yok |
| Durum yönetimi Tauri yerine çekirdekte (`app.rs`) | Testler Tauri olmadan çalışsın | Yok |

## Son denetimden ertelenen küçük işler

1. İki klasör seçme penceresi birden açılabilirse son eklenen, öncekini silebilir (Windows'ta pencere modal olduğu için beklenmez).
2. "Yer açılabilir" toplamı, açık tarayıcının önbelleğini ve çöpe gidemeyecek öğeleri de sayar.
3. Ad çakışması penceresi dosyanın adını söylemez; kopya olarak geri almadan sonra ilk turun sayıları kaybolur.
4. Geçmiş, öğenin neden atlandığını göstermez.
5. "(geri alınan)" eki İngilizce arayüzde de Türkçedir.
6. Şirket ilkesiyle küçültülmüş Geri Dönüşüm Kutusu hesaba katılmaz.
7. Linux `/tmp` içinde açık dosyalar yalnızca taramada denetlenir, taşımadan hemen önce değil.
8. `core:default` yetkisi arayüzün kullandığından geniştir.
9. Geçmişi temizleme düğmesi yoktur; özel npm, pip ve cargo konumları taranmaz.

## Akıllı Bakım (2026-12-17)

| Karar | Neden | Bedeli |
|---|---|---|
| Akıllı Bakım, Genel Bakış ekranının yerini aldı | Tasarımda ilk ekran Akıllı Tarama; disk kartları aynı ekranda kalır | Yer değişirse yalnızca ekran taşınır |
| Tek onay bütün Güvenli öğeleri taşır, Temizlik ekranındaki seçime bakmaz | "Tek onay" kuralı; onay sayıyı ve boyutu söyler | Temizlik'te kaldırılan seçim burada geçerli değildir |
| Seçimi çekirdek yapar (`clean_safe`); arayüz yalnızca tarama kimliği yollar | İncele öğesi bu yoldan taşınamasın | Yok |
| Özet yeni tarama kaydetmez | Büyük Dosyalar ve Kopyalar ekranlarının açık listeleri geçersiz olmasın | Dosyalar özet için yeniden denetlenir, küçük bir gecikme |
| Özetteki büyük dosya eşiği 100 MB | 5.4'teki varsayılan ve Büyük Dosyalar ekranının açılış eşiği | Ekranda başka eşik seçilirse sayı farklıdır |
| Kopya araması yalnızca düğmeyle başlar | Açılışı ağırlaştırmasın | İlk açılışta kopya satırı "Aranmadı" der |
| Kalıntılar ertelendi | Uygulamalar (paket 4) henüz yok | Bu sürümde özet kalıntı göstermez |

### Akıllı Bakım denetiminden ertelenen küçük işler

1. Bakım durdurulunca sonradan gelen dizin ve kopya sonuçları özeti yenilemez.
2. Başka ekranın başlattığı disk gezisi önce biterse kopya araması o dizinle başlar.
3. Taramada açık tarayıcı yüzünden engellenen Güvenli öğe, alt satırda "incelemeni bekliyor"a sayılır.
4. Kopyalar varken alt satırdaki güvenli ve incele toplamı başlıktaki toplamı tutmaz.
5. Onay penceresi, Temizlik ekranındaki seçimin dikkate alınmadığını söylemez.
6. Özetteki tekrar denetimi her kopyayı her Temizlik öğesiyle karşılaştırır; çok öğede yavaşlayabilir.

## Bilgisayar Sağlığı (2026-12-17)

| Karar | Neden | Bedeli |
|---|---|---|
| Geri alma aynı ekrandan, Geçmiş'ten değil | Kullanıcı onayladı; öğe listede kalıyor | Kapatma kaydı tutulmaz |
| Windows'ta açmak `02` + sıfır yazar, önceki işareti geri yazmaz | Görev Yöneticisi de böyle yapar | Üreticiye özel ilk bayt (ör. 06) 02 olur |
| Linux'ta sistem öğesi kullanıcı kopyasıyla kapatılır | Yönetici izni gerekmez | Kopya, paketin sonraki güncellemelerini örter |
| Açarken `X-GNOME-Autostart-enabled=false` da `true` yapılır | Yoksa öğe kapalı kalır | Bir satır daha değişir |
| Ölçümler zincirli: biri bitince 2 sn sonra diğeri | Yavaş bilgisayarda istek birikmesin | Aralık 2 sn'den biraz uzun olabilir |

### Denetimden ertelenen küçük işler

1. CRLF satır sonlu `.desktop` dosyasında değişen satır LF ile yazılır.
2. Aynı dosyada iki `[Desktop Entry]` bölümü varsa `Hidden` sonuncusuna eklenir.
3. Göreli `XDG_CONFIG_DIRS` girdileri süzülmez.
4. UTF-8 olmayan dosya veya değer adları bozuk kimlik üretir (yanlış yere işaret yazılır, bir şey bozulmaz).
5. Başlangıç klasöründeki bağlantı ve junction'lar ile Run anahtarının adsız varsayılan değeri listelenir.
6. `.Exe` gibi karışık harfli uzantılar `.exe` ile birleşmez.
7. Ekrana geri dönülünce ilk işlemci değeri "—" yerine uzun aralığın ortalamasıdır.
8. Aç/kapa düğmesine çift tıklamak yersiz "Öğe değişmiş" uyarısı verebilir.
9. `taskmgr.exe` tam yoluyla değil adıyla başlatılır; Linux'ta göreli PATH girdileri süzülmez.

## Uygulamalar (2026-12-17)

| Karar | Neden | Bedeli |
|---|---|---|
| Store'da sistem imzalı paketler kaldırılamaz sayılır | WinRT "kaldırılamaz" bayrağı vermiyor | Kaldırılabilir bir sistem paketi gizlenebilir |
| "Stub" işaretli Store uygulamaları listelenir | Windows'la gelen Haberler, To Do bunlardır | Kaldırılamayan Uygulama Yükleyicisi de görünür |
| Göreli kaldırıcı yalnızca System32'deki düz bir dosya adıysa çalışır | Kayıt defterindeki değer kullanıcı tarafından yazılabilir | Göreli yollu nadir kaldırıcılar çalışmaz |
| Kayıttaki `msiexec` komutu her zaman `/x {kod}` olarak çalıştırılır | `/I` kurulum komutudur | Yok |
| Paket adı `-` ile başlayamaz, yalnızca izinli karakterler | Seçenek olarak okunmasın | Yok |
| Herhangi bir uygulama kaynağı okunamazsa hiç kalıntı önerilmez | Klasörün kullanılmadığı kanıtlanamaz | Geçici hatada kalıntılar görünmez |
| Yeniden kurulan uygulama hatırlananlardan silinir | Verisi yeniden kullanılıyordur | Yok |
| Yalnızca klasörler kalıntı sayılır | Tek dosyada yanlış eşleşme riski | Tek dosyalık kalıntılar önerilmez |
| Kalıntılar kayıt gittikten 3 sn sonra aranır | Kaldırıcı dosyaları silmeyi sürdürebilir | Kısa bekleme |

### Denetimden ertelenen küçük işler

1. `removed-apps.json` geçici dosya olmadan yazılır; bozuk dosya bir sonraki kaldırmada üzerine yazılır.
2. Ekran kapanırken süren denetim bir yoklama daha başlatabilir.
3. Kaldırıcının çıkış kodu okunmaz; "İptal" sonrası ekran 2 dakikaya kadar "denetleniyor" der.
4. dnf4'ün uzun paket adlarını alt satıra kaydırması, rpm'in çok sahipli dosyaları ve dpkg yönlendirme satırları yanlış ayrıştırılabilir.
5. Tırnaksız yolda klasör adında ".exe" geçerse yanlış program seçilir.
6. Belgeler içindeki bir kurulum klasörü bütünüyle kalıntı önerilebilir (İncele sınıfı, geri alınabilir).
7. Aynı anda iki kaldırmaya karşı koruma yalnızca arayüzdedir.

## Koruma ve Gizlilik (2026-12-17)

| Karar | Neden | Bedeli |
|---|---|---|
| Başka bir koruma açıkken kapalı virüs programı uyarıdır, sorun değil | Bu bilgisayarda Kaspersky kayıtlı ama kapalı, Defender açık | Yok |
| Defender pasif kipteyse (başka virüs programı açık) Defender satırları gösterilmez | Yanlış alarm olurdu | Yok |
| Güvenlik sorgusu 15 sn sınırlı | Takılan WMI ekranı boş bırakmasın | Çok yavaş bilgisayarda "okunamadı" |
| Tarayıcı verisinin geri alınması, desteklenen herhangi bir tarayıcı açıkken yapılmaz | Geçmiş kaydı hangi tarayıcının olduğunu tutmuyor | İlgisiz tarayıcıyı da kapatmak gerekebilir |
| Tarayıcı veritabanı kopya adıyla geri getirilmez; yan dosyası yalnızca ana dosyasıyla döner | Kopya işe yaramaz; eski günlük yeni veritabanını bozar | Çakışan dosyalar çöpte kalır |
| "Windows Güvenlik'i aç" yalnızca bir uyarı veya sorun varken görünür | Tasarım: "sorun veya uyarı varsa" | Yok |

### Denetimden ertelenen küçük işler

1. "Microsoft Defender Antivirus" adıyla kayıtlı Defender ayrıca bir satır olarak görünebilir.
2. PowerShell çıktısı OEM kod sayfasında; Türkçe karakterli virüs programı adları bozuk görünebilir.
3. Taşıma sırasında tarayıcı açılırsa bir profilin dosyalarının bir kısmı taşınıp bir kısmı kalabilir.
4. Gizlilik taraması başarısız olursa kutu mesajsız boş kalır.
5. Onay başlığı satırları değil dosyaları sayar.
6. Bazı Linux sürümlerinde `GeckoMain` adıyla çalışan Firefox açık algılanmayabilir.

## Ana Sayfa ve simgeler (2026-12-17)

| Karar | Neden | Bedeli |
|---|---|---|
| Simge sırası: kayıttaki simge, kurulum klasöründeki `app.ico` ve uygulama adlı program, kaldırıcı | Kayıttaki yol güncellemeden sonra eskiyebilir | Yok |
| Beyaz çizimli Store logoları mavi karoya oturtulur | Windows da böyle gösterir; beyaz zeminde görünmezdi | Yok |
| Ağ yolundaki simgeler hiç okunmaz | Liste donmasın, sunucuya kimlik doğrulama gitmesin | Ağdaki uygulamalar harfli kare gösterir |
| Ana Sayfa'daki test yardımcısı `open()` Akıllı Bakım'a geçer, `openHome()` Ana Sayfa'da kalır | Eski testlerin başlangıcı korunsun | Yok |

### Denetimden ertelenen küçük işler

1. Store ve Linux simgeleri küçültülmeden (en çok 512 KB) gönderilir.
2. Simge önbelleği uygulama kapanana kadar yenilenmez.
3. `.lnk` simgesi için COM başlatılmıyor; bazı başlangıç kısayolları simgesiz kalabilir.
4. Ana Sayfa her açılışta uygulama listesini ve güvenlik sorgusunu yeniden okur.
5. Boyutlar bilinmiyorsa (Linux) Uygulamalar kartı açıklamasız boş kalabilir.
6. İki sayı kutusu ve bir kart bağlantısı aynı adla aynı sayfaya gider; `aria-labelledby` kullanılmalı.

## Yeni ayarlar, kenar çubuğu ve disk ipucu incelemesi (2026-12-17)

Düzeltilenler:
- Başlangıç ekranında kapatılan Zeyra kaydı Ayarlar'da açık görünüyordu; artık `StartupApproved` işareti (Windows) ve `Hidden` / `X-GNOME-Autostart-enabled` (Linux) okunuyor, Ayarlar'dan açınca kapalı işareti siliniyor.
- AppImage içinde geçici bağlama yolu yazılıyordu; artık `$APPIMAGE` yazılıyor.
- Büyük dosya eşiği değişince bakım özeti yeniden isteniyor.
- Windows'ta Zeyra kaldırılınca kendi Run değeri ve işareti siliniyor (NSIS kancası, güncellemede silinmez).

Karar: deb/rpm kaldırılırken kullanıcının `~/.config/autostart/zeyra.desktop` dosyası silinmez (paket betiği root olarak çalışır, kullanıcı klasörüne dokunmamalı). Dosya kalırsa yalnızca açılışta bulunamayan bir komut çalışır; kullanıcı Başlangıç ekranından kapatabilir.

Ertelenenler (küçük):
- Linux `Exec=` satırında `%`, `$`, `` ` ``, `\` kaçışı yok; bu karakterleri içeren yol bozuk kayıt üretir.
- Ayarlar yalnızca Run değerinin adına bakar; başka bir exe'yi (eski kurulum, geliştirme sürümü) gösteriyorsa yine açık görünür.
- Bilgisayarla başlama anahtarında hata mesajı gösterilmiyor; hata sonrası gerçek durum yeniden okunmuyor, hızlı iki tıklama yarışabilir.
- Elle düzenlenmiş liste dışı eşik değerleri boş seçim gösterir; `low_space_percent` 255'i aşarsa ayar dosyası bozuk sayılıp sıfırlanır.
- Disk ipucu: pencere boyutu ya da veri değişince eski yerde kalır; üzerindeki tür kaybolursa çubuk soluk kalır; ilk/son parçada sayfa kenarından taşabilir.
- İpucu yalnızca fareyle açılır (lejant aynı bilgiyi verir); Ayarlar etiketleri denetimlere bağlı değil (denetimlerin kendi etiketi var).
- Açılışta tarama kapalıyken özet, dizin bitse de temizlik taraması olmadan dolmuyor.
- `windows_self_startup_roundtrip` testi bir assert başarısız olursa `HKCU\Software\ZeyraTest-*` anahtarını geride bırakır.

## UX Paket A incelemesi (2026-12-17)

Düzeltilenler: sayfadan geri alınınca bildirimdeki Geri al kapanıyor; bildirimden geri alma yarım kalırsa sayfadaki Geri al yerinde kalıyor; kaldırıcı açıkken "Beklemeyi bırak" artık işe yarıyor; disk okuma çubuğu bu okumada atlanan diskleri paydaya katmıyor.

Ertelenenler (küçük):
- "Yeniden kontrol et" sonrası geçen süre sıfırlanmıyor.
- Ayarlar sıfırlanıp karşılama yeniden görülünce hatırlanan ekran açılıyor (Ana Sayfa yerine).
- Uygulamalar'dan kalıntı taşınınca Ana Sayfa uyarısı ve Akıllı Bakım satırı bakım özeti yenilenene kadar eski sayıyı gösteriyor.
- Bildirimin Esc'i, bir pencereyi Esc ile kapatırken de bildirimi kapatıyor.
- Klavyeyle odaklanan düğme kaybolursa bildirim kendiliğinden kapanmayabilir.
- Bildirim ve "Kaydedildi" metinle birlikte eklendiği için ekran okuyucu her zaman duyurmayabilir.
- Açılışta tarama açıkken Ana Sayfa'daki "Henüz taranmadı" kartı bir an görünüp kayboluyor.
- Kalıntı araması her açılışta yapılıyor (yalnızca okur).
- Sidebar ile useShortcuts arasında döngüsel içe aktarma.
- Disk açıklamasındaki odaklanabilir öğelerin rolü yok.
- Pencere durumu "görünür" bilgisini de saklıyor; Paket B'deki tepsi işinden önce bu bayrak dışarıda bırakılmalı.


## Ertelenen hataların düzeltilmesi (2026-12-17)

Yukarıdaki "ertelenen" listelerindeki hatalar düzeltildi; ayrıntılı liste ve yapılmayanlar:
`docs/superpowers/plans/2026-12-17-ertelenen-hatalar.md`. Yeni kararlar:

| Karar | Neden | Bedeli |
|---|---|---|
| Gerçek çöp çağrıları süreç genelinde tek iş parçacığında | Paralel kabuk/COM çağrıları yığını bozuyordu | Aynı anda iki çöp işi sırayla yapılır |
| Tarayıcı açık olduğu için engelli öğeler "yer açılabilir"e girmez, ayrıca söylenir | Taşınamayan yer vaat edilmesin | Toplam daha küçük görünür |
| `PIP_CACHE_DIR` yalnızca pip'in kendi klasörlerini içeriyorsa önbellek sayılır | Yanlış ayarlanmış değişken kişisel klasörü önermesin | Garip içerikli gerçek pip önbelleği atlanır |
| Liste dışı ayar değerleri en yakın izinli değere çekilir | Tek bozuk sayı bütün ayarları sıfırlamasın | Elle yazılan özel değer korunmaz |
| Kişisel klasörlerdeki (Belgeler, Masaüstü, İndirilenler…) kurulum klasörü kalıntı sayılmaz | Kullanıcının dosyaları olabilir | Oraya kurulan uygulamanın kalıntısı önerilmez |
| Aynı anda tek kaldırıcı (`Busy`) | Paket yöneticileri kilitlenir, kaldırıcılar birbirini bozar | İkinci kaldırma beklemelidir |
| Açılışta tarama kapalıysa kalıntılar açılışta aranmaz | Ayar "açılışta diske dokunma" demek | Kalıntı rozeti Uygulamalar açılana kadar görünmez |
| `.lnk` için COM başlatılmadı | Testte COM'suz iş parçacığında da çalıştı | Yok |
