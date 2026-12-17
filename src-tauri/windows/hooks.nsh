; Zeyra kaldırılınca kendi başlangıç kaydını da siler (Ayarlar > Bilgisayar açılınca başlat).
; Güncelleme sırasında eski sürüm kaldırılırken kayıt korunur: kullanıcının tercihi kalır.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Zeyra"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run" "Zeyra"
  ${EndIf}
!macroend
