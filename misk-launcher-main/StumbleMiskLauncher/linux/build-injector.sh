#!/usr/bin/env bash
# Build the tiny stumble-misk-inject.exe from source.
# Run this on Linux (Arch/Debian/etc) — needs mingw-w64.
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v x86_64-w64-mingw32-gcc >/dev/null; then
  echo "Install mingw-w64. Arch: sudo pacman -S mingw-w64-gcc"
  exit 1
fi

echo "Building injector using mingw-w64-gcc..."
x86_64-w64-mingw32-gcc -O2 -s inject-cli/main.c -o stumble-misk-inject.exe

if [ ! -f "stumble-misk-inject.exe" ]; then
  echo "Build failed (no output exe)."
  exit 1
fi

echo
echo "OK — built stumble-misk-inject.exe"
echo "Now run: ./run.sh"
