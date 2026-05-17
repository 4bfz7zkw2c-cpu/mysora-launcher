#!/usr/bin/env bash
# Stumble Misk — one-shot Linux setup.
#
# Installs protontricks (if missing), builds the tiny injector .exe (if missing),
# and adds a `launch_misk` shortcut to your shell so you can re-run it any time.
#
# After this finishes, just:
#   1. Launch Stumble Guys via Steam (Proton).
#   2. In a terminal: launch_misk      (or ./run.sh from this folder)
#
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

cyan() { printf "\033[36m%s\033[0m\n" "$*"; }
green(){ printf "\033[32m%s\033[0m\n" "$*"; }
red()  { printf "\033[31m%s\033[0m\n" "$*" >&2; }

cyan "[*] Stumble Misk Linux setup"

# 1. protontricks
if ! command -v protontricks >/dev/null; then
  cyan "[*] protontricks not found; trying to install for your distro…"
  if [ -f /etc/os-release ]; then
    . /etc/os-release
    case "$ID" in
      arch|manjaro|endeavouros|garuda)   sudo pacman -S --noconfirm protontricks ;;
      ubuntu|debian|linuxmint|pop|zorin) sudo apt update && sudo apt install -y protontricks ;;
      fedora|nobara)                     sudo dnf install -y protontricks ;;
      opensuse*)                         sudo zypper install -y protontricks ;;
      *) red "[!] Unsupported distro $ID. Install protontricks manually."; exit 1 ;;
    esac
  else
    red "[!] /etc/os-release missing. Install protontricks manually."; exit 1
  fi
fi
green "[+] protontricks installed."

# 2. injector .exe (already shipped, but rebuild if missing)
if [ ! -f "$SCRIPT_DIR/stumble-misk-inject.exe" ]; then
  cyan "[*] Building injector .exe…"
  if ! command -v x86_64-w64-mingw32-gcc >/dev/null; then
    red "[!] mingw-w64 missing. Arch: sudo pacman -S mingw-w64-gcc | Debian: sudo apt install gcc-mingw-w64-x86-64"
    exit 1
  fi
  bash "$SCRIPT_DIR/build-injector.sh"
fi
green "[+] Injector ready: $SCRIPT_DIR/stumble-misk-inject.exe"

# 3. Shell shortcut
read -r -p "Add a 'launch_misk' shortcut to your shell config? (y/N): " yn
if [[ "$yn" =~ ^[Yy]$ ]]; then
  SNIPPET="
# Stumble Misk shortcut
launch_misk() { ( cd \"$SCRIPT_DIR\" && ./run.sh ); }
"
  for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
    [ -f "$rc" ] && ! grep -q 'launch_misk()' "$rc" && echo "$SNIPPET" >> "$rc" && green "[+] Added to $rc"
  done
  if [ -d "$HOME/.config/fish" ]; then
    fishrc="$HOME/.config/fish/config.fish"; touch "$fishrc"
    if ! grep -q 'function launch_misk' "$fishrc"; then
      printf "\nfunction launch_misk\n    cd %q\n    ./run.sh\nend\n" "$SCRIPT_DIR" >> "$fishrc"
      green "[+] Added to $fishrc"
    fi
  fi
fi

echo
green "================================================="
green " Setup complete."
green "================================================="
echo "How to play:"
echo "  1. Launch Stumble Guys via Steam (Proton enabled)."
echo "  2. Reach the main menu."
echo "  3. Run:  launch_misk      (open a NEW terminal first)"
echo "          or:  cd $SCRIPT_DIR && ./run.sh"
