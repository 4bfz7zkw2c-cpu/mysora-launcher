# Stumble Misk — Linux

This folder makes the cheat work on **Linux via Steam Proton**. The
Windows `.exe` launcher won't render its UI under Wine (no WebView2),
so on Linux you use this lightweight CLI instead. Same DLL, same
injection, same end result.

## Fastest path (recommended)

```bash
chmod +x setup.sh run.sh build-injector.sh
./setup.sh
```

`setup.sh` will:
1. Install **protontricks** for your distro (Arch / Debian / Fedora / openSUSE).
2. Verify the prebuilt **`stumble-misk-inject.exe`** is present (rebuilds if not).
3. Optionally add a `launch_misk` shortcut to your shell.

After that, every time you want to play:

1. Open **Stumble Guys** via Steam (with Proton compatibility forced).
2. Reach the main menu.
3. In a terminal: `launch_misk`  (or `./run.sh` from this folder).

You'll see something like:

```
[*] Asking Wine for Stumble Guys's in-prefix PID via Protontricks…
[+] Wine PID: 308
[*] Downloading DLL → /tmp/misk/Stumble.Misk.dll
[*] Injecting (Protontricks)…
OK injected pid=308
[+] Injection succeeded. Have fun.
```

(All those `WARNING:` and `Fontconfig` lines from protontricks are
harmless noise — ignore them. The line that matters is `OK injected`.)

## Manual rebuild of the injector (optional)

If you don't trust the prebuilt `stumble-misk-inject.exe`, build it
yourself from the C source in `inject-cli/main.c`:

```bash
sudo pacman -S mingw-w64-gcc   # Arch
# or: sudo apt install gcc-mingw-w64-x86-64   # Debian/Ubuntu
./build-injector.sh
```

Output: `stumble-misk-inject.exe` (~18 KB, statically self-contained
Win32 binary that does `OpenProcess → VirtualAllocEx →
WriteProcessMemory → CreateRemoteThread on LoadLibraryW`).

## Troubleshooting

| Symptom | Fix |
|---|---|
| `Could not find Stumble Guys's Proton prefix` | Right-click Stumble Guys in Steam → Properties → Compatibility → force Proton 8.0 (or Experimental). Launch the game once. |
| `Stumble Guys is not running` | Launch the game and reach the menu BEFORE running this script. |
| `Could not find Stumble Guys inside the Wine prefix` | Wait a few seconds for the game to fully load past the splash, then retry. |
| `Injection failed` | Try Proton Experimental. Disable EAC if your build of the game has it. |
| Injection succeeds but no menu in-game | The DLL loaded but the cheat itself doesn't initialize under Wine. Nothing the script can fix — that's the cheat's problem. |

## Credits

- Original launcher (Windows): you.
- Linux helper: based on Arthur's verified-working setup
  (protontricks-based PID lookup + C injector).
