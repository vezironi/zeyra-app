# Bilgisayar Sağlığı: tasarım

2026-12-17 · paket 3 · ana belge: `2026-12-16-zeyra-design.md` (bölüm 6 ve 11 geçerlidir)

## Amaç

Bilgisayarın neden yavaş olduğunu anlamak ve açılışı hızlandırmak. Temizlik değil; dosya silinmez.

## Hedefler [K: kullanıcı 2026-12-17de "tamam" dedi]

1. **Bellek ve işlemci:** kullanım oranı ve miktarı, ekran açıkken birkaç saniyede bir yenilenir.
2. **Çok kaynak kullananlar:** belleğe veya işlemciye göre en çok kullanan programlar.
3. **Başlangıç öğeleri:** ad, nereden başladığı, açık/kapalı. Kullanıcının kendi öğeleri açılıp kapatılabilir.

## Yapılmayacaklar

- Program kapatma. Yalnızca sistemin görev yöneticisini açan bir bağlantı (Windows: Görev Yöneticisi; Linux: bulunursa GNOME Sistem İzleyicisi, yoksa bağlantı yok).
- "Optimize et" düğmesi, sağlık puanı, bellek boşaltma.
- Başlangıç öğesini silmek veya programın kendi ayarını değiştirmek.

## Kurallar

- **Devre dışı bırakmak silmek değildir.** Windows'ta Görev Yöneticisi'nin kullandığı işaret yazılır (`Explorer\StartupApproved`); kayıt ve kısayol yerinde kalır. Linux'ta kullanıcının otomatik başlatma klasörüne aynı adlı bir `.desktop` dosyası `Hidden=true` ile yazılır; sistem dosyasına dokunulmaz, kullanıcının kendi dosyasında yalnızca o satır değişir.
- **Geri almak aynı ekrandan yapılır:** kapatılan öğe listede "Kapalı" olarak kalır, tek tıkla eski haline döner. Windows'ta işaretin önceki değeri geri yazılır.
- **Yönetici izni gerekmez** (kural 10). Windows'ta bütün kullanıcılara kurulan öğeler (HKLM ve ortak Başlangıç klasörü) gösterilir ama düğmesi kapalıdır ve nedeni yazar. Linux'ta `/etc/xdg/autostart` öğeleri kullanıcıya özel kopya ile kapatılabildiği için açılıp kapatılabilir.
- Değiştirmeden hemen önce öğe yeniden okunur; tarama sonrası değişmişse işlem yapılmaz ve söylenir (kural 6'nın karşılığı).
- Program listesi aynı adlı süreçleri birleştirir (ör. Chrome'un onlarca süreci tek satır). İşlemci oranı bütün çekirdeklere göre yüzde olarak verilir.

## Kaynaklar

| | Windows | Linux |
|---|---|---|
| Bellek, işlemci, süreçler | `sysinfo` (projede var) | aynı |
| Başlangıç (kullanıcı) | `HKCU\...\CurrentVersion\Run`, `%APPDATA%\...\Startup` | `~/.config/autostart/*.desktop` |
| Başlangıç (herkes) | `HKLM\...\Run` (32 ve 64 bit), `%PROGRAMDATA%\...\StartUp` — yalnızca gösterilir | `/etc/xdg/autostart/*.desktop` — kullanıcı kopyasıyla kapatılır |
| Açık/kapalı işareti | `HKCU` / `HKLM\...\Explorer\StartupApproved\Run`, `Run32`, `StartupFolder`: ilk bayt çift sayı açık, tek sayı kapalı | `Hidden=true` veya `X-GNOME-Autostart-enabled=false` kapalı |

## Değerlendirilen yaklaşımlar

1. **Yalnızca göstermek:** en güvenli, ama açılışı hızlandırma amacını karşılamaz.
2. **Göster + başlangıç öğesini geri alınabilir kapat (seçilen):** amaç karşılanır, geri alma kolay, yönetici izni gerekmez.
3. **Göster + program kapatma + başlangıç öğesi silme:** kaydedilmemiş iş kaybolabilir ve silme geri alınamaz; ana belgedeki "Zeyra program kapatmaz" ilkesine aykırı.

## Yapımcıya bırakılanlar [Ö]

Yenileme aralığı (öneri 2 sn), listedeki program sayısı (öneri 8), zamanlanmış görevler ve systemd kullanıcı servisleri bu pakette yok (ertelenenlere yazılır), menüdeki yer (Akıllı Bakım'ın altı önerilir), ekran düzeni keyra-app dilinde.
