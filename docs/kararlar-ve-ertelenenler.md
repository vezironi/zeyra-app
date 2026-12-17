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
