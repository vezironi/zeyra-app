# Uygulamalar: tasarım

2026-12-17 · paket 4 · ana belge: `2026-12-16-zeyra-design.md` (5.1, 5.5, 6 ve 8 geçerlidir)

## Amaç

Kullanılmayan programları güvenle ve izsiz kaldırmak. Kullanıcı 2026-12-17de aşağıdaki tasarıma "tamam" dedi [K].

## Liste

- **Görünenler:** ad, yayıncı, boyut, kurulma tarihi. Ada göre arama, boyuta ve ada göre sıralama.
- **Windows kaldırma kayıtları:** HKLM (64 ve 32 bit) ve HKCU `Uninstall`. Gizlenenler:
  - `SystemComponent=1`,
  - `ParentKeyName` olanlar (güncellemeler),
  - `ReleaseType` güncelleme veya düzeltme olanlar,
  - `DisplayName` ya da `UninstallString` olmayanlar.
- **Microsoft Store:** Kullanıcının kurduğu uygulamalar ve Windows'la gelip kaldırılabilir işaretli olanlar listelenir. Çatı paketleri (`IsFramework`) ve sistemin kaldırılamaz saydıkları (`NonRemovable`) gösterilmez.
- **Linux:**
  - Masaüstü girdisi (`/usr/share/applications`) olan apt veya dnf paketleri. Masaüstü girdisi olmayan sistem paketleri gösterilmez.
  - Flatpak uygulamaları (kullanıcı ve sistem).
  - Snap paketleri.

## Kaldırma

1. **Onay:** Onay penceresi "Bu işlem geri alınamaz" der.
2. **Windows'ta kaldırıcı:** Uygulamanın kendi kaldırıcısı kabuk kullanmadan başlatılır (`UninstallString`; MSI ise `msiexec /x {kod}`). Yönetici izni gerekiyorsa onu kaldırıcı ister. Zeyra yönetici olarak çalışmaz.
3. **Windows'ta Store uygulaması:** Kullanıcı yetkisiyle kaldırılır (`Remove-AppxPackage`). Paket adı yalnızca izinli karakterlerden oluşuyorsa komuta girer.
4. **Linux:**
   - Önce kuru çalıştırma yapılır (`apt-get -s remove`, `dnf remove --assumeno`) ve silinecek bütün paketler listelenir.
   - Listede temel bir paket varsa işlem engellenir. apt'ta temel paket demek `Essential: yes` ya da `Priority: required/important` demek. dnf'te sabit bir liste kullanılır: çekirdek, systemd, glibc, dnf, rpm, sudo, bash.
   - Paket işlemleri `pkexec` ile, sabit komut listesinden ve kabuksuz çalışır.
   - Flatpak `flatpak uninstall`, Snap `pkexec snap remove` ile kaldırılır.
5. **Bitişi anlamak:** Kaldırıcı kapanınca kayıt yeniden okunur. Bazı kaldırıcılar kendini kopyalayıp hemen kapanır. Bu yüzden kayıt hâlâ duruyorsa 2 dakika boyunca 2 saniyede bir yeniden bakılır. Sonra ekran "Hâlâ kurulu görünüyor" der ve "Yeniden kontrol et" düğmesi gösterir.

## Kalıntılar

- **Ne zaman aranır:** Yalnızca uygulama gerçekten gittiyse, kaldırmadan sonra.
- **Nerede ve nasıl aranır:** Bilinen veri klasörlerinde, tam ad veya kimlikle (Windows'ta büyük/küçük harf fark etmez):
  - Windows: `%APPDATA%`, `%LOCALAPPDATA%` ve `%LOCALAPPDATA%\Programs` altında `{ad}` ve `{yayıncı}\{ad}`. Store için `%LOCALAPPDATA%\Packages\{aile adı}`. Hâlâ duran ve kullanıcı klasöründe olan `InstallLocation` da eklenir.
  - Linux: `~/.config`, `~/.local/share` ve `~/.cache` altında `{ad}` ve `{kimlik}`. Flatpak için `~/.var/app/{kimlik}`, Snap için `~/snap/{ad}`.
- **Aranmayanlar:**
  - 3 karakterden kısa adlar.
  - Ortak klasör adları (Microsoft, Google, Mozilla, Packages, Programs gibi).
  - Yayıncı klasörünün kendisi.
  - Yönetici gerektiren yerler (ProgramData, Program Files).
- **Sınıfı:** Kalıntılar İncele sınıfındadır ve önceden seçilmez. Çöpe taşınır ve geri alınabilir. Güvenlik denetimi Temizlik'le aynı araç türüyle yapılır (kural 8: "Uygulamalar'ın bulduğu kalıntılar silinebilir").
- **Hatırlama:** Zeyra kaldırdığı uygulamaları veri klasöründe hatırlar.
- **Akıllı Bakım bağlantısı:** Akıllı Bakım bu listeden kalıntıları yeniden arar ve özete İncele olarak ekler (5.1). Başka yolla kaldırılmış uygulamaların kalıntıları tahmin edilmez.

## Değerlendirilen yaklaşımlar

1. **Kendi kaldırma motorumuz (dosyaları biz sileriz):** Kaldırıcıların yaptığı kayıt ve servis temizliğini atlar, sistemi bozabilir. Elendi.
2. **Uygulamanın kendi kaldırıcısı ya da paket yöneticisi, sonra kalıntı araması (seçilen):** Yazılım bilgisini kaldırıcıya bırakır, bize yalnızca artanlar kalır.
3. **Kalıntıları ad benzerliğiyle de arama:** Daha çok bulur ama yanlış klasörü önerme riski var. Ana belge "tam ad veya kimlik" diyor. Elendi.

## Deneme

Kaldırma, geliştirme bilgisayarındaki gerçek uygulamalarda denenmez (ana belge 8). Deneme için HKCU'ya kaydedilen küçük bir sahte uygulama kurulur; kendi kaldırıcısı kendi klasörünü silen bir betiktir. Linux kodu komut çıktısı örnekleriyle test edilir.

## Yapımcıya bırakılanlar [Ö]

- Boyutun kaynağı (`EstimatedSize`; yoksa kurulum klasörünün boyutu ya da boş).
- Ekran düzeni (keyra-app dili).
- Menüdeki yer (Bilgisayar Sağlığı'nın altı).
- Uygulama simgeleri bu pakette yoktur.
