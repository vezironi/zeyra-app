# Zeyra: tasarım belgesi

Tarih: 2026-12-16 · Durum: onaylandı (2026-12-17)

İşaretler: **[K]** kullanıcının kararı, **[Ö]** bizim önerimiz (itiraz edilebilir).

## 1. Amaç

Zeyra, slane.app'ten esinlenen bir bilgisayar temizleme ve bakım uygulamasıdır. Slane yalnızca macOS'ta çalışır; Zeyra aynı deneyimi Windows ve Linux'a getirir.

- **[K]** slane.app'in yaptığı işi yapan bir uygulama.
- **[K]** Yalnızca Windows ve Linux.
- **[K]** Altyapı Rust, arayüz Tauri.
- **[Ö]** Niyetin, uygulamayı kendi markanla satmak olduğunu varsayıyoruz.
- **[Ö]** Çalışma adı "Zeyra" (klasör adından). Yayından önce isim ve marka araştırması gerekir.

Hedef kullanıcı: diski dolan, neyin silinebileceğinden emin olamayan kişi; ayrıca `node_modules`, derleme çıktısı ve paket önbelleği biriktiren geliştirici.

## 2. Hedefler, kapsam dışı ve kaçınılacaklar

**[Ö] İlk sürüm kapalı test sürümüdür**, herkese açık satış sürümü değildir. Kod imzalama, isim araştırması, dağıtım ve güncelleme bildirimi, satış aşamasının işidir ve herkese açık yayından önce tamamlanmalıdır.

**İlk sürümün hedefleri**
1. Tek taramayla geri kazanılabilecek alanı göstermek.
2. Her öğenin ne olduğunu ve silinirse ne olacağını sade dille açıklamak.
3. Dosya silme işlemlerini geri alınabilir yapmak.
4. Windows ve Linux'ta aynı arayüz ve aynı güvenlik kuralları.

**Kapsam dışı (sonraki aşamalar):** lisans, deneme süresi ve ödeme; tanıtım sitesi; otomatik güncelleme; zamanlanmış tarama; tepsi simgesi; komut satırı aracı; benzer fotoğraflar; bulut temizliği; performans; gizlilik; zararlı yazılım temizliği; macOS ve mobil.

**Kaçınılacaklar (bunlar olursa ürün başarısızdır)**
- Kullanıcının istediği bir dosyayı kaybetmek.
- Korkutarak temizlik yaptırmak: "847 sorun bulundu!" gibi abartılı uyarılar yok.
- Kazanılan alanı olduğundan büyük göstermek.
- Slane'in adını, logosunu, metinlerini veya görsellerini kullanmak.
- Kayıt defteri (registry) temizliği: faydası belirsiz, riski yüksek.

## 3. Değerlendirilen yaklaşımlar

| Yol | Artısı | Eksisi |
|---|---|---|
| **A. Tauri (seçilen) [K]** | Cilalı arayüz kolay, kurulum küçük, paketleme hazır | TypeScript de girer; Linux'ta web motoru farkları |
| B. Slint | Neredeyse tamamen Rust, düşük bellek | Tasarım emeği fazla, ticari lisans incelenmeli |
| C. egui | En hızlı prototip | Satılacak ürün için teknik görünüm |

Tauri seçildi: arayüz bu üründe güvenin ana kaynağı, ağır iş ise zaten Rust'ta.

## 4. Ekranlar ve akış

Solda sabit menü: Akıllı Tarama, Temizlik, Disk Haritası, Büyük Dosyalar, Kopyalar, Uygulamalar; altta Geçmiş ve Ayarlar.

```
+------------------+-------------------------------------------+
| Akıllı Tarama    |  18,4 GB yer açılabilir                   |
| Temizlik         |  6,1 GB güvenli · 12,3 GB incelemeni      |
| Disk Haritası    |                   bekliyor                |
| Büyük Dosyalar   |                                           |
| Kopyalar         |  [x] Paket önbellekleri  2,1 GB  Güvenli  |
| Uygulamalar      |  [x] Tarayıcı önbelleği  4,0 GB  Güvenli  |
|                  |  [ ] node_modules        6,3 GB  İncele   |
|                  |  [ ] Geçici dosyalar     1,5 GB  İncele   |
| Geçmiş           |  [ ] Kopyalar            4,5 GB  İncele   |
| Ayarlar          |                                           |
|                  |  Seçili: 6,1 GB              [ Temizle ]  |
+------------------+-------------------------------------------+
```

(Sayılar örnektir. Büyük Dosyalar, toplama katılmadan listenin altında ayrı bir bağlantı olarak görünür.)

Akış: **Tara → İncele → Onayla → Çöpe taşı → Geri al veya çöpü boşalt.**

- İlk açılışta uygulama tek ekranda neyi yapıp neyi yapmadığını anlatır. Hesap istemez.
- Tarama ilerlemesi görünür ve iptal edilebilir.
- "Temizle", öğe sayısı ve toplam boyutla bir onay gösterir.
- Sonuç ekranı başarılı, atlanan ve başarısız öğeleri nedenleriyle ayrı verir.

**Çöp ve boş alan:** Çöpe taşımak tek başına yer açmaz. Sonuç ekranı "6,1 GB çöpe taşındı. Yer, çöp boşaltılınca açılacak." der ve iki düğme sunar: **Geri al** ve **Zeyra'nın taşıdıklarını kalıcı sil**. İkincisi ayrı onay ister ve yalnızca Zeyra'nın taşıdığı öğeleri siler; kullanıcının çöpteki diğer dosyalarına dokunmaz.

**Dil ve görünüm [Ö]:** Türkçe ve İngilizce; sistem diline göre açılır, Ayarlar'dan değişir. Açık ve koyu tema sistemi izler. Klavyeyle kullanılabilir. Görsel dil özgün olacak; ilk uygulama aşamasında ana ekran taslağı ayrıca gösterilecek.

## 5. Araçlar

### 5.1 Akıllı Tarama
Temizlik, Büyük Dosyalar ve Kopyalar taramalarını çalıştırır, Zeyra ile kaldırılmış uygulamaların kalıntılarını ekler ve özetler. Daha önce başka yolla kaldırılmış uygulamaların kalıntıları tahmin edilmez [Ö].

"Yer açılabilir" toplamı **[Ö]**: aynı dosya bir kez sayılır; kopyalarda korunan dosya düşülür; Büyük Dosyalar toplama girmez, çünkü büyük olmak gereksiz olmak değildir. Bunlar "Ayrıca 12 büyük dosya var" gibi ayrı gösterilir.

### 5.2 Temizlik

| Kategori | Windows | Linux | Sınıf |
|---|---|---|---|
| Geçici dosyalar (7 günden eski) | `%TEMP%` | `/tmp` içinde kullanıcıya ait olanlar | İncele |
| Küçük resim önbelleği | Yok (Explorer kilitliyor) | `~/.cache/thumbnails` | Güvenli |
| Tarayıcı önbelleği (Chrome, Edge, Brave, Firefox) | `%LOCALAPPDATA%` altındaki profiller | `~/.cache` altındaki profiller | Güvenli |
| Paket önbellekleri (npm, pip, cargo) | Aracın varsayılan konumu | Aracın varsayılan konumu | Güvenli |
| Çökme raporları | `%LOCALAPPDATA%\CrashDumps` | Yok | İncele |
| Proje artıkları (`node_modules`, Rust `target`) | Taranan klasörler | Taranan klasörler | İncele |
| Sistem paket önbelleği | Yok | apt, dnf | İncele, geri alınamaz |

- Geçici dosyalar İncele sınıfındadır, çünkü içlerinde kurtarılmış belge veya kullanıcının kendi işi olabilir [Ö]. Yaş, oluşturma ve değişiklik tarihlerinin yenisine göre hesaplanır; kullanımdaki dosyalar atlanır. `/tmp` bellekte (tmpfs) duruyorsa kategori gösterilmez: zaten yeniden başlatınca silinir ve oradaki çöp kalıcı değildir.
- Çerez, geçmiş, parola ve oturum verisine dokunulmaz; yalnızca önbellek klasörleri.
- Tarayıcı açıksa kategori seçilemez ve "Önce Chrome'u kapat" der. Zeyra program kapatmaz.
- Proje artığı, yanında ilgili proje dosyası (`package.json`, `Cargo.toml`) varsa sayılır.
- Listede olmayan önbellekler gösterilmez; genel "cache" adına göre tahmin yapılmaz.

### 5.3 Disk Haritası
Seçilen disk veya klasörü iç içe kutularla, gerçek disk kullanımına göre gösterir. Kutuya tıklayınca içine girilir, üstteki yol ile geri dönülür. Küçük öğeler "Diğer" altında birleşir. Okunamayan klasörler toplamdan gizlenmez, ayrıca belirtilir. Buradan dosya yöneticisinde açma ve çöpe taşıma yapılabilir; korunan yollarda çöpe taşıma kapalıdır.

### 5.4 Büyük Dosyalar ve Kopyalar
- Varsayılan alan kullanıcının ev klasörüdür; klasör eklenebilir.
- **Büyük:** varsayılan eşik 100 MB; boyut, tarih ve türe göre süzülür. Hepsi İncele sınıfındadır.
- **Kopya:** 1 MB ve üzeri dosyalar; önce boyut, sonra kısmi özet, sonra tam BLAKE3 özeti karşılaştırılır. Aynı dosyaya giden hard link'ler kopya sayılmaz.
- Her grupta en az bir dosya kalır; bu kural arayüzde değil çekirdekte uygulanır. Hiçbir kopya önceden seçilmez; "en eskisi kalsın" gibi toplu seçim sunulur.
- Program klasörleri, gizli klasörler, `.git` ve `node_modules` kopya aramasına girmez.

### 5.5 Uygulamalar
- **Windows:** kayıt defterindeki kaldırma kayıtları ve Microsoft Store uygulamaları.
- **Linux:** masaüstü girdisi olan apt ve dnf paketleri, Flatpak ve Snap. Masaüstü girdisi olmayan sistem paketleri gösterilmez.
- Kaldırma, uygulamanın kendi kaldırıcısı veya paket yöneticisiyle yapılır. Çöpten geri alınamaz; onay ekranı bunu açıkça söyler.
- Linux'ta kaldırma, başka paketleri de silecekse liste önce gösterilir. Temel sistem paketi etkilenecekse işlem engellenir.
- Kaldırma sonrası kalıntılar bilinen veri klasörlerinde tam uygulama adı veya kimliğiyle aranır. Kalıntılar İncele sınıfındadır ve çöpe taşınır.
- Uygulama güncelleme ilk sürümde yoktur.

### 5.6 Geçmiş ve Ayarlar
- Geçmiş: tarih, öğeler, boyut, sonuç ve mümkünse "Geri al". Öğe çöpten silinmişse bunu söyler. Eski konumda aynı adlı dosya varsa üzerine yazmaz, kullanıcıya sorar.
- Ayarlar: dil, tema, taranan klasörler, hariç tutulan klasörler, büyük dosya eşiği.

## 6. Güvenlik kuralları

Bu kurallar çekirdekte uygulanır; arayüz hatası bunları aşamaz.

1. Tarama diskte hiçbir şeyi değiştirmez.
2. Yalnızca "Güvenli" öğeler önceden seçilidir. Güvenli: uygulamanın kendiliğinden yeniden oluşturduğu veri.
3. Dosyalar sistem çöpüne gider. Çöp kullanılamıyorsa (ağ sürücüsü, sığmayan dosya) öğe atlanır ve bildirilir; kendiliğinden kalıcı silme yapılmaz. Windows'ta seçilenler Geri Dönüşüm Kutusu'nun kalan kotasını aşacaksa Windows eski öğeleri kalıcı silebilir; bu yüzden işlem başlamadan durur ve kullanıcıdan seçimi azaltmasını veya kutuyu boşaltmasını ister [Ö].
4. Geri alınamayan üç işlem vardır: uygulama kaldırma, sistem paket önbelleği, Zeyra'nın çöpe taşıdıklarını kalıcı silme. Her biri ayrı onay ister.
5. Arayüz çekirdeğe silinecek yol değil, tarama sonucundaki öğe kimliğini gönderir.
6. Silmeden hemen önce yol, tür, boyut ve değişiklik zamanı yeniden denetlenir; değişen öğe atlanır.
7. Sembolik bağlantı ve Windows junction'ları izlenmez.
8. Korunan yollar (Windows, Program Files, `/usr`, `/etc`, `/boot` vb., ev klasörünün kendisi ve kullanıcının hariç tuttukları) silinemez. Disk Haritası, Büyük Dosyalar ve Kopyalar ayrıca şunları silemez [Ö]: uygulama verisi ve ayarları (`AppData`, `~/.config`, `~/.local`, `~/.ssh`, `~/.gnupg`, tarayıcı profilleri) ve Belgeler, Resimler gibi ana klasörlerin kendisi. Bu ana klasörlerin içindeki dosyalar silinebilir. Uygulama verisi içinde yalnızca Temizlik'in tanımlı kategorileri ve Uygulamalar'ın bulduğu kalıntılar silinebilir.
9. Yalnızca bulutta duran dosyalar (OneDrive vb.) okunmaz, böylece indirilmeleri tetiklenmez.
10. Uygulama yönetici olarak çalışmaz. Linux'ta paket işlemleri `pkexec` ile, sabit komut listesinden ve kabuk kullanmadan çalışır. Windows'ta izni uygulamanın kendi kaldırıcısı ister.
11. Dosya adları ve tarama sonuçları bilgisayardan çıkmaz. İlk sürüm internete hiç bağlanmaz.

## 7. Teknik yapı [Ö]

```
zeyra-app/
  crates/zeyra-core/   tarama, kurallar, silme, geri alma, geçmiş
  src-tauri/           Tauri kabuğu: komutlar ve ilerleme olayları
  ui/                  React + TypeScript
```

- `zeyra-core` Tauri'ye bağımlı değildir; böylece tek başına test edilir ve ileride komut satırı aracına temel olur.
- Çekirdeğin parçaları: `scan` (dosya gezme), `rules` (kategori tanımları), `safety` (korunan yollar ve denetim), `trash` (çöp ve geri alma), `apps` (uygulama listesi ve kaldırma), `history`. Sisteme özel kod `platform/windows` ve `platform/linux` altında, ortak arayüzün arkasındadır.
- Silme için tek bir giriş noktası vardır; bütün araçlar `safety` denetiminden geçer.
- Tarama arka planda paralel çalışır, sonuçları parça parça yollar, iptal edilebilir.
- Geçmiş ve ayarlar kullanıcının uygulama veri klasöründe tutulur; geçmiş için SQLite. Temizlik kaydı işlemden önce açılır, böylece yarıda kapanan işlem Geçmiş'te görünür.
- Hata yaklaşımı: tek öğenin hatası işi durdurmaz. İzin yok, dosya kullanımda ve öğe değişti durumları ayrı ayrı bildirilir.

**Desteklenen sistemler:** Windows 10 22H2 ve Windows 11 (x64); Ubuntu 22.04 ve üstü, Debian 12 ve üstü, güncel Fedora (x64).
**Paketler:** Windows için NSIS kurulumu; Linux için `.deb`, `.rpm` ve AppImage. Windows'ta genel yayın için kod imzalama sertifikası gerekir.

## 8. Test ve kabul

- Çekirdek kuralları test önce yazılarak geliştirilir. Testler yalnızca geçici klasörlerde oluşturulan dosyaları siler.
- Zorunlu güvenlik testleri: korunan yol, sembolik bağlantı/junction, tarama sonrası değişen dosya, kopya grubunda son dosya, geri almada ad çakışması, çöpün kullanılamaması, Geri Dönüşüm Kutusu kotasının aşılması.
- Her değişiklikte Windows ve Linux'ta otomatik test. Elle denemeler sanal makinede yapılır; kaldırma işlemleri geliştirme bilgisayarında denenmez.
- WSL geliştirme için yeterlidir; yayın öncesi gerçek Ubuntu ve Fedora masaüstü denemesi gerekir.

İlk sürüm şu durumda hazırdır: beş araç iki sistemde de çalışır, zorunlu testler geçer, çöpe taşınan dosyalar (çöp boşaltılmadıysa) özgün yerine geri döner ve tarama sırasında arayüz donmaz.

## 9. Yapım sırası [Ö]

1. Çekirdek: güvenlik, çöp, geri alma, geçmiş.
2. Uygulama kabuğu ve Temizlik (uçtan uca ilk çalışan sürüm).
3. Disk Haritası, Büyük Dosyalar, Kopyalar.
4. Uygulamalar.
5. Akıllı Tarama, çeviriler, paketler ve gerçek sistem denemeleri.

Lisans ve ödeme, site ve kalan araçlar ayrı tasarımlarla ele alınır.

## 10. Yapımcıya bırakılanlar

Kütüphane seçimleri, renkler ve yazı tipleri, veritabanı şeması, kutu haritasının çizim yöntemi, komut ve olay adları. Koşul: 6. bölümdeki kurallar değişmez.


## 11. Genişletilen kapsam [K] (2026-12-17)

Kullanıcı, ilk sürümün kapsamını örnek üründeki araçları da içerecek şekilde genişletti ve şu sırayı onayladı. 2. bölümdeki "kapsam dışı" listesinin yerine bu geçer.

1. **Dosyalar:** Büyük Dosyalar, Kopyalar, Disk Haritası. Bütün diskleri kapsar (4. ve 5.4 bölümlerindeki "varsayılan ev klasörü" kuralının yerine). Uygulama, sistem ve geliştirici klasörleri Büyük Dosyalar ile Kopyalar listesine girmez.
2. **Akıllı Bakım:** hepsini tek düğmeyle tarar; yalnızca güvenli olanları tek onayla taşır.
3. **Bilgisayar Sağlığı:** bellek, işlemci, çok kaynak kullanan programlar, başlangıç öğeleri.
4. **Uygulamalar:** 5.5 bölümü.
5. **Koruma ve Gizlilik:** Windows Güvenlik ve güvenlik duvarının durumu; tarayıcı geçmişi ve çerezler.

Yapılmayacaklar: kendi virüs tarayıcımız, "bellek temizleme", dosya parçalayıcı. Sonraya kalanlar (internet gerektirir): bulut temizliği, uygulama güncellemeleri.

Arayüz keyra-app ile aynı tasarım dilindedir; bütün denetimler özeldir.
