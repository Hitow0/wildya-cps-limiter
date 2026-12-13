; Crochets de l'installeur NSIS (WCL-038), insérés par Tauri dans son script d'installation.

; Désinstallation : retire le démarrage avec Windows. L'application écrit elle-même cette valeur
; dans la clé Run de l'utilisateur (autostart.rs) ; l'installeur ne la connaît pas. Une mise à
; jour la garde.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Wildya CPS Limiter"
  ${EndIf}
!macroend

; « Supprimer les données de l'application » coché : retire aussi les réglages. Ils sont rangés
; dans %APPDATA%\Wildya\CPS Limiter (store.rs), hors des dossiers que Tauri supprime.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RMDir /r "$APPDATA\Wildya\CPS Limiter"
    RMDir "$APPDATA\Wildya"
  ${EndIf}
!macroend
