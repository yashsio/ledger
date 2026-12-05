#!/usr/bin/env bash
# Builds a macOS .app bundle (and optional DMG / ZIP) for Ledger.
# Must run on macOS with the Xcode Command Line Tools installed.
#
# Usage:
#   ./packaging/macos/make_app.sh
#   ./packaging/macos/make_app.sh --dmg
#   ./packaging/macos/make_app.sh --target x86_64-apple-darwin --dmg --zip
#   ./packaging/macos/make_app.sh --version 0.2.0 --dmg --zip
#
# Output:
#   dist/Ledger.app
#   dist/Ledger-<version>-<arch>.dmg      (with --dmg)
#   dist/Ledger-<version>-<arch>.zip      (with --zip)
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
fi
cd "$ROOT"

VERSION="${VERSION:-$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')}"
HOST_ARCH="$(uname -m)"
case "$HOST_ARCH" in
  arm64) TARGET="${TARGET:-aarch64-apple-darwin}" ;;
  x86_64) TARGET="${TARGET:-x86_64-apple-darwin}" ;;
  *) echo "unsupported architecture: $HOST_ARCH" >&2; exit 1 ;;
esac
MAKE_DMG=0
MAKE_ZIP=0

usage() {
  sed -n '2,15p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --target)
      TARGET="$2"
      shift 2
      ;;
    --version)
      VERSION="$2"
      shift 2
      ;;
    --dmg)
      MAKE_DMG=1
      shift
      ;;
    --zip)
      MAKE_ZIP=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

case "$TARGET" in
  aarch64-apple-darwin) ARCH="arm64" ;;
  x86_64-apple-darwin) ARCH="x86_64" ;;
  *) echo "unsupported target: $TARGET" >&2; exit 1 ;;
esac

BUNDLE_VERSION="${VERSION%%-*}"

if command -v rustup >/dev/null 2>&1; then
  rustup target add "$TARGET" >/dev/null 2>&1 || true
fi

export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
echo "Building ledger $VERSION for $TARGET"
cargo build --release --locked --target "$TARGET"

APP="dist/Ledger.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

install -m 755 "target/$TARGET/release/ledger" "$APP/Contents/MacOS/ledger"
install -m 644 LICENSE "$APP/Contents/Resources/LICENSE"

ICON_SRC="packaging/ledger-1024.png"
if [ ! -f "$ICON_SRC" ]; then
  if command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w 1024 -h 1024 packaging/ledger.svg -o /tmp/ledger-1024.png
    ICON_SRC="/tmp/ledger-1024.png"
  elif command -v magick >/dev/null 2>&1; then
    magick -background none packaging/ledger.svg -resize 1024x1024 /tmp/ledger-1024.png
    ICON_SRC="/tmp/ledger-1024.png"
  else
    echo "error: packaging/ledger-1024.png is missing and no SVG rasterizer is available" >&2
    exit 1
  fi
fi

ICONSET="dist/ledger.iconset"
ICNS="dist/ledger.icns"
rm -rf "$ICONSET" "$ICNS"
mkdir -p "$ICONSET"

if command -v sips >/dev/null 2>&1; then
  for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$ICON_SRC" \
      --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" "$ICON_SRC" \
      --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
  done
elif command -v magick >/dev/null 2>&1; then
  for size in 16 32 128 256 512; do
    double=$((size * 2))
    magick "$ICON_SRC" -resize "${size}x${size}" "$ICONSET/icon_${size}x${size}.png"
    magick "$ICON_SRC" -resize "${double}x${double}" "$ICONSET/icon_${size}x${size}@2x.png"
  done
else
  echo "error: sips or ImageMagick is required to build the icon" >&2
  exit 1
fi

iconutil -c icns -o "$ICNS" "$ICONSET"
install -m 644 "$ICNS" "$APP/Contents/Resources/ledger.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Ledger</string>
  <key>CFBundleDisplayName</key><string>Ledger</string>
  <key>CFBundleExecutable</key><string>ledger</string>
  <key>CFBundleIdentifier</key><string>com.ledger.Ledger</string>
  <key>CFBundleVersion</key><string>$BUNDLE_VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>ledger.icns</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.finance</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

echo "Built: $(pwd)/$APP"

if [ -n "${CODESIGN_IDENTITY:-}" ]; then
  echo "Signing $APP with $CODESIGN_IDENTITY"
  codesign --force --deep --options runtime --timestamp \
    --sign "$CODESIGN_IDENTITY" "$APP"
  codesign --verify --deep --strict --verbose=2 "$APP"
else
  # Ad-hoc signing is free and avoids the misleading "app is damaged"
  # Gatekeeper error on Apple silicon. Users still confirm the first launch.
  echo "Ad-hoc signing $APP (no Developer ID configured)"
  codesign --force --deep --sign - "$APP"
fi

if [ "$MAKE_DMG" -eq 1 ]; then
  DMG="dist/ledger-$VERSION-macos-$ARCH.dmg"
  rm -f "$DMG" "$DMG.sha256"
  hdiutil create -volname Ledger -srcfolder "$APP" -ov -format UDZO "$DMG" >/dev/null
  (
    cd dist
    shasum -a 256 "$(basename "$DMG")" > "$(basename "$DMG").sha256"
  )
  echo "Built: $(pwd)/$DMG"
fi

if [ "$MAKE_ZIP" -eq 1 ]; then
  ZIP="dist/ledger-$VERSION-macos-$ARCH.zip"
  rm -f "$ZIP" "$ZIP.sha256"
  ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"
  (
    cd dist
    shasum -a 256 "$(basename "$ZIP")" > "$(basename "$ZIP").sha256"
  )
  echo "Built: $(pwd)/$ZIP"
fi
