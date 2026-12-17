# Hakkında, destek bağlantısı ve güncelleme — kısa tasarım

Tarih: 2026-12-17. İstek: keyra-app'teki gibi Buy Me a Coffee bağlantısı, sürüm gösterimi ve güncelleme sistemi.

## Kullanıcının kararları
- Yayınlar `vezironi/zeyra-app` deposunun GitHub yayınlarında. Bunun çalışması için depo herkese açık olmalı
  (kullanıcı açar). Geliştirme `dev` dalında, `main` yayın dalı; yayın `main` üstündeki `v*` etiketiyle başlar.

## Ne yapılır
- **Ayarlar > Hakkında:** sürüm (`getVersion`), "Güncellemeleri denetle" (sonuç satırda yazar), "Otomatik güncelle"
  anahtarı (ayar `auto_update`, varsayılan açık), "Zeyra'yı destekle" → `https://buymeacoffee.com/vezironidev`.
- **Açılışta denetim:** yalnızca yayın derlemesinde. Yeni sürüm varsa ve otomatik güncelleme açıksa indirip kurar,
  yeniden başlatır; kapalıysa altta "Zeyra X hazır · Kur" bildirimi. Kurulum olmazsa (ör. deb/rpm) "İndir"
  bağlantısı yayınlar sayfasını açar.
- **Kabuk:** `tauri-plugin-updater`, `tauri-plugin-process`, `tauri-plugin-opener` (JS); izinler yalnızca bu
  işler için; dış bağlantı yalnızca Buy Me a Coffee ve GitHub yayınları.
- **Yayın akışı:** `.github/workflows/release.yml` — Windows (nsis) ve Linux (deb, rpm, appimage), imzalı,
  taslak yayın + `latest.json`. İmza anahtarı depoda değil; GitHub gizli değerleri `TAURI_SIGNING_PRIVATE_KEY`
  ve `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.

## Yaklaşımlar
- keyra-app'in yolunu izlemek (seçilen): aynı eklentiler ve akış, bilinen ve çalışan.
- Ayrı açık yayın deposu: kullanıcı istemedi.
