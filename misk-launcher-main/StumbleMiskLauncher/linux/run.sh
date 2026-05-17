#!/usr/bin/env bash
# Stumble Misk — Linux helper.
#
# Downloads the latest Stumble.Misk.dll, finds the running Stumble Guys
# process inside the Steam Proton prefix, and injects the DLL via the
# tiny stumble-misk-inject.exe (run through Proton in the same prefix).
#
# Requirements:
#   - Steam + Stumble Guys installed and launched at least once via Proton.
#   - Stumble Guys must already be RUNNING (in the menu) when you run this.
#   - curl, awk, grep available (default on every distro).
#
# Usage:  ./run.sh
#
set -euo pipefail

DLL_URL="https://github.com/wirtea/misk-loader-files/releases/download/2.5.5/Stumble.Misk.dll"
APPID=1677740
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INJECTOR="${SCRIPT_DIR}/stumble-misk-inject.exe"

log()  { printf "\033[36m[*]\033[0m %s\n" "$*"; }
ok()   { printf "\033[32m[+]\033[0m %s\n" "$*"; }
err()  { printf "\033[31m[!]\033[0m %s\n" "$*" >&2; }

# --- Verify protontricks is installed ---
if ! command -v protontricks >/dev/null; then
  err "Missing protontricks. Please install it first (e.g. via your package manager)."
  exit 1
fi

# --- Verify the injector is present ---
if [ ! -f "$INJECTOR" ]; then
  err "Missing: ${INJECTOR}"
  err "Build it first (see README.md → 'Build the injector')."
  exit 1
fi

# --- Auto-launch Stumble Guys via Steam if not already running ---
if ! pgrep -fi "Stumble Guys.exe" >/dev/null; then
  if command -v steam >/dev/null; then
    log "Stumble Guys not running — launching via Steam (appid $APPID)…"
    steam -applaunch "$APPID" >/dev/null 2>&1 &
  else
    err "Stumble Guys is not running and the 'steam' command is not on your PATH."
    err "Open Steam manually, launch Stumble Guys, then click Launch again."
    exit 1
  fi
  log "Waiting up to 90s for Stumble Guys to appear…"
  for i in $(seq 1 90); do
    sleep 1
    pgrep -fi "Stumble Guys.exe" >/dev/null && break
    if [ "$i" = "90" ]; then
      err "Stumble Guys never showed up. Make sure Steam is logged in and Proton is enabled for the game."
      exit 1
    fi
  done
  # Give the game a few more seconds to actually load past the splash.
  log "Game detected — waiting 8s for it to finish loading…"
  sleep 8
fi

# --- Get the in-Wine PID via protontricks tasklist ---
log "Asking Wine for Stumble Guys's in-prefix PID via Protontricks…"
WINE_PID=""
TASKLIST_OUT="$(protontricks -c "wine cmd.exe /c tasklist 2>/dev/null" $APPID 2>/dev/null || true)"
if [ -n "$TASKLIST_OUT" ]; then
  WINE_PID="$(printf '%s\n' "$TASKLIST_OUT" \
    | tr -d '\r' \
    | awk 'tolower($0) ~ /stumble guys\.exe/ { for (i=1;i<=NF;i++) if ($i ~ /^[0-9]+$/) { print $i; exit } }')"
fi
if [ -z "$WINE_PID" ]; then
  err "Could not find Stumble Guys inside the Wine prefix."
  err "Make sure the game is fully loaded (past the splash) and try again."
  exit 1
fi
ok "Wine PID: ${WINE_PID}"

# --- Download fresh DLL into /tmp so Wine can see it at Z:\tmp\ ---
TARGET_DIR="/tmp/misk"
mkdir -p "$TARGET_DIR"
TARGET="${TARGET_DIR}/Stumble.Misk.dll"
log "Downloading DLL → $TARGET"
curl -fsSL -o "$TARGET" "$DLL_URL"
WIN_DLL_PATH="Z:\\tmp\\misk\\Stumble.Misk.dll"

# --- Inject ---
log "Injecting (Protontricks)…"
if protontricks -c "wine \"$INJECTOR\" \"$WINE_PID\" \"$WIN_DLL_PATH\"" $APPID; then
  ok "Injection succeeded. Have fun."
else
  err "Injection failed. See output above."
  err "Common causes: Stumble Guys ran with EAC enabled (turn it off), or Protontricks can't see Wine processes."
  exit 1
fi
