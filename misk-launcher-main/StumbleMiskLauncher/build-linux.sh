#!/usr/bin/env bash
# ============================================================================
# Stumble Misk Launcher — Linux build script
#
# Run this inside WSL2 (Ubuntu) or any Debian/Ubuntu system.
# It installs everything needed and produces a single binary you can run.
#
# Usage (from WSL2 Ubuntu, inside this folder):
#   chmod +x build-linux.sh
#   ./build-linux.sh
#
# Output:
#   stumble-misk-launcher              <- the binary, ready to ship
# ============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "==> Installing system dependencies (sudo password may be required)…"
if command -v apt-get >/dev/null 2>&1; then
  sudo apt-get update
  sudo apt-get install -y \
    build-essential \
    curl \
    wget \
    file \
    pkg-config \
    libssl-dev \
    libwebkit2gtk-4.1-dev \
    libxdo-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    gstreamer1.0-plugins-good \
    gstreamer1.0-plugins-bad \
    gstreamer1.0-libav
elif command -v pacman >/dev/null 2>&1; then
  sudo pacman -Sy --needed --noconfirm \
    base-devel curl wget file pkgconf openssl \
    webkit2gtk-4.1 xdotool libayatana-appindicator librsvg \
    gst-plugins-good gst-plugins-bad gst-libav
else
  echo "Unsupported distro. Install the Tauri 2 Linux deps manually:"
  echo "  https://v2.tauri.app/start/prerequisites/#linux"
  exit 1
fi

echo "==> Ensuring Rust is installed…"
if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
  # shellcheck disable=SC1090
  source "$HOME/.cargo/env"
fi

echo "==> Building (release)… first build can take 5-15 min."
cd src-tauri
cargo build --release

BIN="target/release/stumble-misk-launcher"
if [ ! -f "$BIN" ]; then
  echo "Build did not produce $BIN — something went wrong."
  exit 1
fi

cp "$BIN" "$SCRIPT_DIR/stumble-misk-launcher"
chmod +x "$SCRIPT_DIR/stumble-misk-launcher"

echo ""
echo "============================================================"
echo "  DONE."
echo ""
echo "  Binary:   $SCRIPT_DIR/stumble-misk-launcher"
echo ""
echo "  This is a SINGLE FILE — the injector .exe and run.sh are baked"
echo "  inside it. You can ship just this one file."
echo ""
echo "  To run:    chmod +x stumble-misk-launcher && ./stumble-misk-launcher"
echo ""
echo "  After the first successful injection it installs itself as"
echo "  ~/.local/bin/launch-misk so users can just type:  launch-misk"
echo "============================================================"
