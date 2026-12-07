; FormPly3D Vault – Windows-Installer (NSIS 3)
; Installiert für alle Benutzer nach C:\Programme\FormPly3D Vault (Administratorrechte nötig).
; Eine ältere Fassung im Benutzerordner (bis 1.0.0-Vorabversionen) wird dabei entfernt.
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"

!define APP "FormPly3D Vault"
!define EXE "FormPly3D-Vault.exe"
!define REGKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\FormPly3D-Vault"
!ifndef VERSION
  !define VERSION "1.0.6"
!endif
!ifndef DIST
  !define DIST "..\..\dist\windows"
!endif

Name "${APP}"
OutFile "${DIST}\FormPly3D-Vault-Setup-${VERSION}.exe"
InstallDir "$PROGRAMFILES64\${APP}"
InstallDirRegKey HKLM "Software\${APP}" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} – Installation"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "© 2026 Peter Schäfer (Peter Klecks), GNU AGPL v3 oder später"

!define MUI_ICON "..\..\apps\vault\assets\formply3d-vault.ico"
!define MUI_UNICON "..\..\apps\vault\assets\formply3d-vault.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "${APP} jetzt starten"
; started through Explorer, so the Vault runs as the signed-in user and not with the
; installer's administrator rights (those would not see the user's network drives)
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchAsUser

Function LaunchAsUser
  Exec '"$WINDIR\explorer.exe" "$INSTDIR\${EXE}"'
FunctionEnd

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${DIST}\LICENSE.txt"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "German"

Function .onInit
  SetRegView 64
  SetShellVarContext all
FunctionEnd

Function un.onInit
  SetRegView 64
  SetShellVarContext all
FunctionEnd

; Earlier test versions installed per user into %LOCALAPPDATA%\Programs: remove that copy,
; its shortcuts and its entry in "Apps", so only one FormPly3D Vault is left.
Function RemoveUserInstall
  ReadRegStr $0 HKCU "Software\${APP}" "InstallDir"
  StrCmp $0 "" done
  StrCmp $0 $INSTDIR done
  Delete "$0\${EXE}"
  Delete "$0\LICENSE.txt"
  Delete "$0\THIRD_PARTY_LICENSES.txt"
  Delete "$0\THIRD_PARTY_NOTICES.txt"
  Delete "$0\Uninstall.exe"
  RMDir "$0"
  SetShellVarContext current
  Delete "$SMPROGRAMS\${APP}\${APP}.lnk"
  Delete "$SMPROGRAMS\${APP}\${APP} deinstallieren.lnk"
  RMDir "$SMPROGRAMS\${APP}"
  Delete "$DESKTOP\${APP}.lnk"
  SetShellVarContext all
  DeleteRegKey HKCU "${REGKEY}"
  DeleteRegKey HKCU "Software\${APP}"
  done:
FunctionEnd

Section "${APP}" SecMain
  SectionIn RO
  ; a running Vault would keep its files locked
  nsExec::Exec 'taskkill /IM "${EXE}" /F'
  Call RemoveUserInstall
  SetOutPath "$INSTDIR"
  File "${DIST}\${EXE}"
  File "${DIST}\LICENSE.txt"
  File "${DIST}\THIRD_PARTY_LICENSES.txt"
  File "${DIST}\NOTICE.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\${APP}"
  CreateShortcut "$SMPROGRAMS\${APP}\${APP}.lnk" "$INSTDIR\${EXE}"
  CreateShortcut "$SMPROGRAMS\${APP}\${APP} deinstallieren.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKLM "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "${REGKEY}" "DisplayName" "${APP}"
  WriteRegStr HKLM "${REGKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${REGKEY}" "Publisher" "Peter Schäfer (Peter Klecks)"
  WriteRegStr HKLM "${REGKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKLM "${REGKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${REGKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "${REGKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${REGKEY}" "NoRepair" 1
  WriteRegStr HKLM "${REGKEY}" "URLInfoAbout" "https://www.FormPly3D.de"
SectionEnd

Section "Verknüpfung auf dem Desktop" SecDesktop
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\${EXE}"
SectionEnd

LangString DESC_Main ${LANG_GERMAN} "Das Programm (Pflicht)."
LangString DESC_Desktop ${LANG_GERMAN} "Eine Verknüpfung auf dem Desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} $(DESC_Main)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_Desktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  nsExec::Exec 'taskkill /IM "${EXE}" /F'
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\THIRD_PARTY_LICENSES.txt"
  Delete "$INSTDIR\NOTICE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${APP}\${APP}.lnk"
  Delete "$SMPROGRAMS\${APP}\${APP} deinstallieren.lnk"
  RMDir "$SMPROGRAMS\${APP}"
  Delete "$DESKTOP\${APP}.lnk"
  DeleteRegKey HKLM "${REGKEY}"
  DeleteRegKey HKLM "Software\${APP}"
  ; Bibliothek, Index, Vorschaubilder und Einstellungen des Benutzers bleiben erhalten
SectionEnd
