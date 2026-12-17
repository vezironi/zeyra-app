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
