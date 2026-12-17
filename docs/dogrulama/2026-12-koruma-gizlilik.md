# Koruma ve Gizlilik doğrulaması

Tarih: 2026-12-17 · Windows 11 Pro · paket 5

| Denetim | Sonuç |
|---|---|
| Çekirdek testleri | 274/274 |
| Arayüz testleri | 88/88 |
| Güvenlik durumu, Windows'un ölçümüyle | Gerçek zamanlı koruma açık, tanımlar bugün, güvenlik duvarı üç profilde açık; `Get-MpComputerStatus`, `Get-NetFirewallProfile` ile aynı. Kayıtlı ama kapalı Kaspersky, Defender açıkken uyarı olarak gösteriliyor. |
| Tarayıcı izleri | Edge ve Brave'in geçmiş ve çerez dosyaları bulundu; açık olan Brave'inkiler kilitli. Parola ve yer imi dosyası listelenmedi. Gerçek tarayıcı dosyası taşınmadı; taşıma ve geri alma sahte profillerle test edildi. |
| Ekran görüntüsü | Alınmadı: kullanıcının açık Zeyra'sı ikinci kopyanın açılmasını engelliyor. |

Bağımsız denetim kritik sorun bulmadı: izin listesi dışındaki hiçbir dosya taşınamıyor. Bulunan sorunlar testle yeniden üretilip düzeltildi:

1. Geri alma tarayıcı açıkken de yapılıyor ve veritabanının `-wal`/`-journal` dosyasını ana dosyadan ayrı geri getirebiliyordu; artık tarayıcı açıkken geri alma yapılmaz, veritabanı kopya adıyla geri getirilmez, yan dosya yalnızca ana dosyasıyla döner.
2. Başka bir virüs programı korurken pasif kipteki Defender "kapalı" sorunu gibi görünüyordu.
3. Hiç yüklenmemiş tanımlar "65535 gün önce" gibi uydurma bir değerle gösteriliyordu.
4. PowerShell sorgusunun zaman sınırı yoktu; artık 15 sn sonra durdurulur ve "okunamadı" denir. Konsol penceresi de artık açılmıyor.
5. Linux'ta `ufw disable` sonrası güvenlik duvarı "açık" görünebiliyordu; artık `/etc/ufw/ufw.conf` okunuyor.

## Bilinen sınırlar

- Linux'ta çalıştırılmadı. Bazı Linux sürümlerinde Firefox süreci `GeckoMain` adıyla çalışır; açık olduğu algılanmayabilir, Linux denemesinde bakılmalı.
- Gizlilik yalnızca Chrome, Edge, Brave ve Firefox'u kapsar; Firefox geçmişi bu sürümde yoktur.
