# Stumble Misk Launcher — Cross-Platform

One-click loader for the Stumble Misk cheat. Works on **Windows** and
**Linux** (via Steam Proton).

```
.
├── src/             ← Tauri frontend (HTML/CSS/JS) — same UI on both OS
├── src-tauri/       ← Rust backend (download / launch / inject)
├── build-windows.bat   ← Windows build
├── build-linux.sh      ← Linux build (WSL2 / Ubuntu / Arch)
├── linux/           ← Linux helper (run.sh + prebuilt injector .exe)
└── README.md        ← you are here
```

## Windows

The `.exe` GUI launcher: pretty UI, downloads the latest `Stumble.Misk.dll`
fresh on every run, launches Stumble Guys via Steam, injects, then closes.

**Build (one-time, ~10–30 min first build):**

1. Install [Rust](https://rustup.rs) and [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with the *Desktop C++ workload*.
2. From this folder: `build-windows.bat`
3. Output: `src-tauri\target\release\stumble-misk-launcher.exe`

**Use:** double-click the `.exe`, click **Launch**.

## Linux

Same GUI as Windows. The Launch button internally runs `linux/run.sh`,
which uses `protontricks` to find Stumble Guys' PID inside the Proton
prefix and invokes the prebuilt `stumble-misk-inject.exe` to inject the
DLL.

**Build (one-time, easiest in WSL2 Ubuntu — ~5 min setup, ~10 min build):**

1. In Windows PowerShell: `wsl --install -d Ubuntu` and reboot when prompted.
2. Open Ubuntu, copy this folder into your WSL home (`cp -r /mnt/c/path/to/folder ~/`).
3. From inside the folder:
   ```bash
   chmod +x build-linux.sh
   ./build-linux.sh
   ```
4. Output: `stumble-misk-launcher` (a single Linux binary, ~10 MB).

**Use:** keep the binary right next to the `linux/` folder, then:
```bash
./stumble-misk-launcher
```
Click **Launch** like on Windows. You can also run `linux/run.sh` directly
from a terminal if you don't want the GUI.

See `linux/README.md` for the protontricks setup and troubleshooting.

## Credits

- Author surfaces: [stumblemisk.ru](https://stumblemisk.ru/) and
  [github.com/wirtea](https://github.com/wirtea).
- Cheat DLL: `wirtea/misk-loader-files` release 2.5.5.
- Linux helper: protontricks-based PID lookup + statically-built C
  injector (verified working on Arch + Proton Experimental).
