# Linux (WSL, Ubuntu 26.04) doğrulaması — 2026-12-17

Ortam: WSL2 Ubuntu 26.04, Rust 1.100, Node 24, pnpm 12; WebKitGTK 2.52. Uygulama Xvfb sanal ekranında
(`GDK_BACKEND=x11`) yayın derlemesiyle açıldı, ekranlar tıklanarak gezildi. Hiçbir şey taşınmadı, hiçbir paket kaldırılmadı.

## Sonuç
- `cargo fmt --check`, `cargo clippy -D warnings`: temiz.
- Çekirdek: 264/264 (Windows'a özel 38 test Linux'ta derlenmez). Arayüz: 165/165.
- `pnpm tauri build --bundles deb,rpm,appimage`: üçü de üretildi (deb 9 MB, rpm 9 MB, AppImage 92 MB).
- Ekranlar: Ana Sayfa, Akıllı Bakım, Temizlik (cargo/npm önbellekleri), Büyük Dosyalar, Kopyalar, Disk Haritası,
  Bilgisayar Sağlığı (otostart öğeleri), Uygulamalar (apt paketleri, simgeleriyle), Koruma, Geçmiş, Ayarlar açıldı.
  `Ctrl+8` kısayolu çalıştı. — `linux-wsl-ekranlar.png`

## Bulunan ve düzeltilenler
- Salt okunur bağlamalar (WSL çekirdek başlıkları) disk sayılıyor, "%0 boş yer" uyarısı çıkıyordu → salt okunur diskler dışarıda (Windows'ta CD/DVD için de geçerli).
- Bilgisayar Sağlığı iş parçacıklarını (tokio-rt-worker, gmain…) program diye listeliyordu → yalnızca süreçler.
- Ana Sayfa Uygulamalar kartı Linux'ta boştu (paket boyutu bilinmiyor) → boyut yoksa ada göre.
- Koruma'daki seviye noktası adın üstünde ayrı satırdaydı (Windows'ta da) → adın solunda.
- Testler: Windows'a özel olanlar işaretlendi, boyut beklentileri platformun ölçüsüne bağlandı (Linux'ta disk bloğu),
  Linux paket testleri bilgisayardaki snap/apt'tan bağımsız yapıldı. `self_entry.rs` biçim farkı giderildi; Linux'ta kullanılmayan `SIZE` sabiti yalnızca Windows'ta.

## Açık kalanlar
- snap ya da flatpak kurulu olup çalışmıyorsa (snapd hizmeti kapalı) bütün uygulama listesi okunamaz sayılır ve boş görünür. Kaynakları ayırmak gerekir (kaldırıldı mı denetimi kaynağa göre kalmalı).
- Gerçek paket kaldırma (pkexec + apt/dnf/snap/flatpak) denenmedi.
- Bu WSL'de güvenlik duvarı yok; Koruma "Etkin değil" gösteriyor (doğru).
