# Büyük Dosyalar ve Kopyalar'da disk ayrımı — kısa tasarım

Tarih: 2026-12-17. İstek: kullanıcının bir yedek diski var; Büyük Dosyalar'da (ve onayıyla Kopyalar'da)
yedekteki dosyaların yanlışlıkla çöpe taşınmasını istemiyor.

## Ne yapılır

- **Disk süzgeci** (Büyük Dosyalar ve Kopyalar): "Tüm diskler" + dosyası olan her disk (`Yedek (E:)`).
- **Büyük Dosyalar, Tüm diskler:** liste diske göre bölümlere ayrılır; başlıkta disk adı, dosya sayısı, toplam.
- **Kopyalar:** bir grup disklere yayılabilir. Süzgeç o diskte dosyası olan grupları gösterir; grubun öbür
  disklerdeki dosyaları bağlam için görünür ama seçilemez; toplu seçim ("en eskisi/en yenisi kalsın")
  yalnızca seçili diskteki dosyaları seçer. Grup birden çok diske yayılıyorsa her satırda disk adı yazar.
- **Onay uyarısı:** seçimde ana disk dışındaki bir diskten dosya varsa onayda "3 dosya Yedek (E:) diskinde."
  Ana disk: ev klasörünü taşıyan disk; çekirdek `disks()` onu listenin başına koyar.

## Yaklaşımlar

- Süzgeç + bölümler + onay uyarısı (seçilen): görünürlük ve son kontrol birlikte.
- Yalnızca süzgeç: "Tüm diskler"de karışık liste kalır, reddedildi.
- Yedek diski "dokunulmaz" işaretlemek: Ayarlar > Dokunulmayacak klasörler zaten bunu yapar; kullanıcıya hatırlatılır.

## Kısıtlar

Çekirdek değişmez; silme kapısı aynı. Türkçe + İngilizce metin. Test önce yazılır.
