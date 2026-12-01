#!/usr/bin/env bash
# Builds a self-contained Linux AppImage for Ledger.
#
# The bundle includes the application, desktop entry, icons, libxkbcommon,
# libwayland-client, their non-system dependencies, and XKB keyboard data.
# GPU drivers, X11, and the C runtime come from the host, as AppImage expects.
#
# Requires appimagetool. Put it on PATH, or point APPIMAGETOOL at an extracted
# copy:
#
#   curl -fsSL -o appimagetool-x86_64.AppImage \
#     https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage
#   chmod +x appimagetool-x86_64.AppImage
#   ./appimagetool-x86_64.AppImage --appimage-extract
#   APPIMAGETOOL="$PWD/squashfs-root/AppRun" packaging/linux/appimage.sh
#
# Usage:
#   packaging/linux/appimage.sh
#   packaging/linux/appimage.sh --version 0.2.1 --target x86_64-unknown-linux-gnu
#   packaging/linux/appimage.sh --skip-build
#
# Output:
#   dist/ledger-<version>-<arch>.AppImage
#   dist/ledger-<version>-<arch>.AppImage.sha256
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
fi
cd "$ROOT"

VERSION="${VERSION:-$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')}"
TARGET="${TARGET:-$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')}"
if [ -z "$TARGET" ]; then
  TARGET="x86_64-unknown-linux-gnu"
fi
ARCH="${ARCH:-x86_64}"
SKIP_BUILD=0

usage() {
  sed -n '2,28p' "$0" | sed 's/^# \{0,1\}//'
}

while [ $# -gt 0 ]; do
  case "$1" in
    --version)
      VERSION="$2"
      shift 2
      ;;
    --target)
      TARGET="$2"
      shift 2
      ;;
    --arch)
      ARCH="$2"
      shift 2
      ;;
    --skip-build)
      SKIP_BUILD=1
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

if [ "$SKIP_BUILD" -eq 0 ]; then
  echo "Building ledger $VERSION for $TARGET"
  cargo build --release --locked --target "$TARGET"
fi

BIN="target/$TARGET/release/ledger"
HOST_TARGET="$(rustc -vV 2>/dev/null | sed -n 's/^host: //p')"
if [ ! -f "$BIN" ] && [ "$TARGET" = "$HOST_TARGET" ] && [ -f "target/release/ledger" ]; then
  BIN="target/release/ledger"
fi
if [ ! -f "$BIN" ]; then
  echo "error: $BIN not found (did the build succeed?)" >&2
  exit 1
fi

APPIMAGETOOL="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
if [ -z "$APPIMAGETOOL" ]; then
  cat >&2 <<'EOF'
error: appimagetool not found.

Download and extract it, then rerun with APPIMAGETOOL set:

  curl -fsSL -o appimagetool-x86_64.AppImage \
    https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage
  chmod +x appimagetool-x86_64.AppImage
  ./appimagetool-x86_64.AppImage --appimage-extract
  APPIMAGETOOL="$PWD/squashfs-root/AppRun" packaging/linux/appimage.sh --skip-build
EOF
  exit 1
fi

STAGE_NAME="ledger-$VERSION-$ARCH.AppDir"
STAGE="dist/$STAGE_NAME"
OUT="dist/ledger-$VERSION-$ARCH.AppImage"

rm -rf "$STAGE" "$OUT" "$OUT.sha256"
mkdir -p "$STAGE/usr/bin" \
         "$STAGE/usr/lib" \
         "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/icons/hicolor/256x256/apps" \
         "$STAGE/usr/share/icons/hicolor/scalable/apps"

install -Dm755 "$BIN" "$STAGE/usr/bin/ledger"
install -Dm755 packaging/linux/AppRun "$STAGE/AppRun"

if [ -f packaging/ledger-256.png ]; then
  install -Dm644 packaging/ledger-256.png \
    "$STAGE/usr/share/icons/hicolor/256x256/apps/ledger.png"
elif command -v rsvg-convert >/dev/null 2>&1; then
  rsvg-convert -w 256 -h 256 packaging/ledger.svg \
    -o "$STAGE/usr/share/icons/hicolor/256x256/apps/ledger.png"
elif command -v magick >/dev/null 2>&1; then
  magick -background none packaging/ledger.svg -resize 256x256 \
    "$STAGE/usr/share/icons/hicolor/256x256/apps/ledger.png"
else
  echo "error: packaging/ledger-256.png is missing and no SVG rasterizer is available" >&2
  exit 1
fi
install -Dm644 packaging/ledger.svg \
  "$STAGE/usr/share/icons/hicolor/scalable/apps/ledger.svg"
cp "$STAGE/usr/share/icons/hicolor/256x256/apps/ledger.png" "$STAGE/ledger.png"

sed 's|__OUT__/bin/ledger|ledger|g' packaging/ledger.desktop \
  > "$STAGE/ledger.desktop"
install -Dm644 "$STAGE/ledger.desktop" \
  "$STAGE/usr/share/applications/ledger.desktop"

# Resolve a shared library through the loader cache, common multiarch paths, or
# the Nix store (for local builds on NixOS).
find_library() {
  local name="$1" path dir
  if command -v ldconfig >/dev/null 2>&1; then
    path="$(ldconfig -p 2>/dev/null | awk -v n="$name" '$1 == n { print $NF; exit }')"
    if [ -n "$path" ] && [ -e "$path" ]; then
      printf '%s\n' "$path"
      return 0
    fi
  fi
  for dir in ${LD_LIBRARY_PATH:-}; do
    if [ -e "$dir/$name" ]; then
      printf '%s\n' "$dir/$name"
      return 0
    fi
  done
  for dir in /usr/lib/x86_64-linux-gnu /usr/lib64 /usr/lib /lib/x86_64-linux-gnu /lib64 /lib; do
    if [ -e "$dir/$name" ]; then
      printf '%s\n' "$dir/$name"
      return 0
    fi
  done
  if [ -d /nix/store ]; then
    for path in /nix/store/*/lib/"$name"; do
      if [ -e "$path" ]; then
        printf '%s\n' "$path"
        return 0
      fi
    done
  fi
  return 1
}

# Copy a library and its non-system dependencies. GPU drivers, X11, and the C
# runtime must come from the host.
copy_library() {
  local source="$1" base dep
  [ -e "$source" ] || return 0
  base="$(basename "$source")"
  case "$base" in
    linux-vdso.so.*|ld-linux*.so.*|libc.so.*|libm.so.*|libdl.so.*|libpthread.so.*|librt.so.*|libgcc_s.so.*|libstdc++.so.*)
      return 0
      ;;
    libGL.so.*|libEGL.so.*|libGLX.so.*|libOpenGL.so.*|libvulkan.so.*|libdrm.so.*|libgbm.so.*)
      return 0
      ;;
    libX11.so.*|libxcb.so.*|libXau.so.*|libXdmcp.so.*|libXext.so.*|libXrender.so.*|libXfixes.so.*|libXcursor.so.*|libXrandr.so.*|libXi.so.*)
      return 0
      ;;
  esac
  if [ -e "$STAGE/usr/lib/$base" ]; then
    return 0
  fi
  cp -L "$source" "$STAGE/usr/lib/$base"
  echo "  bundled $base"
  if command -v ldd >/dev/null 2>&1; then
    while IFS= read -r dep; do
      [ -n "$dep" ] || continue
      case "$dep" in
        /*) copy_library "$dep" ;;
      esac
    done < <(ldd "$source" 2>/dev/null | awk '/=> \// { print $3 } $1 ~ /^\// { print $1 }')
  fi
}

if [ -z "${LEDGER_APPIMAGE_SKIP_LIBS:-}" ]; then
  for lib in \
    libxkbcommon.so.0 \
    libwayland-client.so.0 \
    libwayland-cursor.so.0 \
    libwayland-egl.so.1
  do
    if path="$(find_library "$lib")"; then
      copy_library "$path"
    fi
  done
  if [ -n "${LEDGER_APPIMAGE_EXTRA_LIBS:-}" ]; then
    IFS=':' read -r -a extra <<<"$LEDGER_APPIMAGE_EXTRA_LIBS"
    for path in "${extra[@]}"; do
      copy_library "$path"
    done
  fi
fi

# Bundle XKB data so keyboard input works on systems without /usr/share/X11/xkb.
if [ -z "${LEDGER_APPIMAGE_SKIP_XKB:-}" ]; then
  XKB_ROOT=""
  if [ -n "${LEDGER_APPIMAGE_XKB_ROOT:-}" ]; then
    XKB_ROOT="$LEDGER_APPIMAGE_XKB_ROOT"
  elif [ -d /usr/share/X11/xkb ]; then
    XKB_ROOT="/usr/share/X11/xkb"
  elif [ -d /nix/store ]; then
    for dir in /nix/store/*-xkeyboard-config-*/share/X11/xkb; do
      [ -d "$dir" ] && XKB_ROOT="$dir"
    done
  fi
  if [ -n "$XKB_ROOT" ] && [ -d "$XKB_ROOT" ]; then
    mkdir -p "$STAGE/usr/share/X11"
    cp -a "$XKB_ROOT" "$STAGE/usr/share/X11/xkb"
    echo "  bundled XKB data from $XKB_ROOT"
  else
    echo "warning: XKB data not found; the AppImage will use host keyboard data" >&2
  fi
fi

echo "Creating $OUT"
# appimagetool and mksquashfs disagree when SOURCE_DATE_EPOCH is set, which is
# common in Nix shells. Unset it for this invocation.
env -u SOURCE_DATE_EPOCH ARCH="$ARCH" "$APPIMAGETOOL" --no-appstream "$STAGE" "$OUT"

(
  cd dist
  sha256sum "$(basename "$OUT")" > "$(basename "$OUT").sha256"
)

echo "Packaged: $ROOT/$OUT"
echo "Checksum: $ROOT/$OUT.sha256"
