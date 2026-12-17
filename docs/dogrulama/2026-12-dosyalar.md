# Dosyalar paketi doğrulaması

Tarih: 2026-12-17 · Windows 11 Pro · Disk Haritası, Büyük Dosyalar, Kopyalar

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri | 166/166 |
| Arayüz testleri | 52/52 |
| Üç diskin dizini (dolu alan yaklaşık 440 GB) | İlk okuma yaklaşık 23 sn, sonrakiler 5 sn |
| Kopya araması | 2 sn |
| Gerçek uygulamada kopya taşıma ve geri alma | Geçti; yalnızca denemenin oluşturduğu dosyayla |
| Gerçek disklerde koruma | Sistem, program, oyun ve profil klasörleri kilitli |

Bağımsız güvenlik denetimi bir kritik ve dokuz önemli sorun buldu; hepsi testle yeniden üretilip düzeltildi. En önemlisi: iki yere bağlı bir diskte aynı dosya iki kopya sanılıyor ve tek kopyası taşınabiliyordu.

## Bilinen sınırlar

- Linux'ta çalıştırılmadı; yalnızca tür denetiminden geçti.
- Gerçek OneDrive dosyası ve iki yere bağlı gerçek disk denenmedi; ikisi de benzetimle sınandı.
- Programlar kurulum kayıtlarından ve bilinen klasör adlarından tanınır. Tanınmayan taşınabilir program haritada kilitli değildir; taşırken uyarı gösterilir.
- Kopya aramasına proje klasörleri, gizli klasörler, program dosyaları ve 1 MB altı dosyalar girmez.
- "Son kopya gidiyor" uyarısı, yalnızca kopya araması yapıldıysa verilebilir.

![Disk Haritası](disk-haritasi.png)
