#!/usr/bin/env sh
# Installs the unpacked Ledger release into the current user's XDG prefix.
#
# Usage:
#   ./install.sh
#   PREFIX=/usr/local ./install.sh
set -eu

PREFIX="${PREFIX:-$HOME/.local}"
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

install -Dm755 "$HERE/ledger-bin" "$PREFIX/bin/ledger-bin"
install -Dm755 "$HERE/ledger" "$PREFIX/bin/ledger"
install -Dm644 "$HERE/com.ledger.Ledger.desktop" \
  "$PREFIX/share/applications/com.ledger.Ledger.desktop"
install -Dm644 "$HERE/ledger.svg" \
  "$PREFIX/share/icons/hicolor/scalable/apps/ledger.svg"
install -Dm644 "$HERE/ledger.png" \
  "$PREFIX/share/icons/hicolor/256x256/apps/ledger.png"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$PREFIX/share/applications" >/dev/null 2>&1 || true
fi

printf 'Installed Ledger into %s\n' "$PREFIX"
printf 'Make sure %s/bin is on your PATH.\n' "$PREFIX"
