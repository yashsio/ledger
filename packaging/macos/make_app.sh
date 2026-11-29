#!/usr/bin/env bash
# Builds a macOS .app bundle (and optional DMG) for Ledger.
# Must run on macOS with the Xcode Command Line Tools installed.
#
# Usage:
#   ./packaging/macos/make_app.sh            # native arch
#   ./packaging/macos/make_app.sh --dmg      # also build a DMG
set -euo pipefail

cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$0")/../.."

ARCH="$(uname -m)"
case "$ARCH" in
  arm64) TARGET="aarch64-apple-darwin" ;;
  x86_64) TARGET="x86_64-apple-darwin" ;;
  *) echo "unsupported architecture: $ARCH" >&2; exit 1 ;;
esac

rustup target add "$TARGET" >/dev/null 2>&1 || true

echo "Building ledger for $TARGET"
cargo build --release --target "$TARGET"

APP="dist/Ledger.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "target/$TARGET/release/ledger" "$APP/Contents/MacOS/ledger"

ICON_SRC="packaging/ledger.svg"
ICONSET="dist/ledger.iconset"
ICNS="dist/ledger.icns"
rm -rf "$ICONSET" "$ICNS"
mkdir -p "$ICONSET"
if command -v rsvg-convert >/dev/null 2>&1; then
  RVG="rsvg-convert"
elif command -v magick >/dev/null 2>&1; then
  RVG="magick"
else
  echo "rsvg-convert or ImageMagick required to build the icon" >&2
  exit 1
fi
for size in 16 32 128 256 512; do
  s2=$((size * 2))
  if [ "$RVG" = "rsvg-convert" ]; then
    rsvg-convert -w "$size" -h "$size" "$ICON_SRC" -o "$ICONSET/icon_${size}x${size}.png"
    rsvg-convert -w "$s2" -h "$s2" "$ICON_SRC" -o "$ICONSET/icon_${size}x${size}@2x.png"
  else
    magick "$ICON_SRC" -resize "${size}x${size}" "$ICONSET/icon_${size}x${size}.png"
    magick "$ICON_SRC" -resize "${s2}x${s2}" "$ICONSET/icon_${size}x${size}@2x.png"
  fi
done
iconutil -c icns -o "$ICNS" "$ICONSET"
cp "$ICNS" "$APP/Contents/Resources/ledger.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Ledger</string>
  <key>CFBundleDisplayName</key><string>Ledger</string>
  <key>CFBundleExecutable</key><string>ledger</string>
  <key>CFBundleIdentifier</key><string>com.ledger.Ledger</string>
  <key>CFBundleVersion</key><string>0.2.0</string>
  <key>CFBundleShortVersionString</key><string>0.2.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>ledger.icns</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

echo "Built: $(pwd)/$APP"

if [ "${1:-}" = "--dmg" ]; then
  hdiutil create -volname Ledger -srcfolder "$APP" -ov -format UDZO dist/Ledger.dmg
  echo "Built: $(pwd)/dist/Ledger.dmg"
fi