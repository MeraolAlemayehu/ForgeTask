; ForgeTask NSIS installer hooks.
;
; Tauri's NSIS template already creates a Start Menu shortcut and offers a "Create desktop
; shortcut" checkbox on the finish page. We always create the desktop shortcut so that the
; result is the same however the installer is run (interactive, /P passive or /S silent), and
; we remove it again on uninstall. User data in %APPDATA%\com.forgetask.app is never touched by
; upgrades; the uninstaller only removes it if the user ticks "Delete the application data".

!macro NSIS_HOOK_POSTINSTALL
  Call CreateOrUpdateDesktopShortcut
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$DESKTOP\${PRODUCTNAME}.lnk"
!macroend
