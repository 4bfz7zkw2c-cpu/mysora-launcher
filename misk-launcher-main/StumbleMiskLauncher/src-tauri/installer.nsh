; ─────────────────────────────────────────────────────────────────────────
; installer.nsh — Stumble Misk installer hook
;
; Detects whether Microsoft Visual C++ Redistributable 2015-2022 (x64) is
; installed. If not, downloads vc_redist.x64.exe from Microsoft (aka.ms
; permanent redirect) and runs it silently.
;
; Why: Stumble.Misk.dll is built with /MD (dynamic CRT). Without the
; redistributable the DLL fails to load and the launcher reports a
; cryptic error. Most Stumble Guys players already have it (Steam +
; the game install it as a prerequisite) but a fresh-Windows install
; does not, so we make the installer self-healing.
; ─────────────────────────────────────────────────────────────────────────
!include "LogicLib.nsh"
!include "FileFunc.nsh"

!macro NSIS_HOOK_POSTINSTALL
  ; Force 64-bit registry view so the check works from a 32-bit installer.
  SetRegView 64
  ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Installed"
  ${If} $0 != 1
    DetailPrint "Visual C++ Redistributable 2015-2022 (x64) not found."
    DetailPrint "Downloading from Microsoft..."
    InitPluginsDir
    nsExec::ExecToLog 'powershell -NoProfile -ExecutionPolicy Bypass -Command "try { Invoke-WebRequest -Uri https://aka.ms/vs/17/release/vc_redist.x64.exe -OutFile \"$PLUGINSDIR\vc_redist.x64.exe\" -UseBasicParsing } catch { exit 1 }"'
    Pop $1
    ${If} ${FileExists} "$PLUGINSDIR\vc_redist.x64.exe"
      DetailPrint "Installing Visual C++ Redistributable (silent)..."
      ExecWait '"$PLUGINSDIR\vc_redist.x64.exe" /install /quiet /norestart' $0
      DetailPrint "Visual C++ Redistributable installed."
    ${Else}
      DetailPrint "Could not download VC++ Redistributable automatically."
      DetailPrint "If the launcher fails to start, install manually from:"
      DetailPrint "  https://aka.ms/vs/17/release/vc_redist.x64.exe"
    ${EndIf}
  ${Else}
    DetailPrint "Visual C++ Redistributable 2015-2022 (x64) already installed."
  ${EndIf}
  SetRegView lastused
!macroend
