#!/usr/bin/env bash
# Builds a portable Linux release tarball for Ledger.
#
# Usage (from anywhere in the repo):
#   packaging/linux/package.sh
#   packaging/linux/package.sh --version 0.2.0 --target x86_64-unknown-linux-gnu
#   packaging/linux/package.sh --skip-build
#
# Output:
#   dist/ledger-<version>-<target>.tar.gz
#   dist/ledger-<version>-<target>.tar.gz.sha256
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
SKIP_BUILD=0

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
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

STAGE_NAME="ledger-$VERSION-linux-${TARGET%%-*}"
STAGE="dist/$STAGE_NAME"
ARCHIVE="dist/$STAGE_NAME.tar.gz"

rm -rf "$STAGE" "$ARCHIVE" "$ARCHIVE.sha256"
mkdir -p "$STAGE"

install -Dm755 "$BIN" "$STAGE/ledger-bin"
install -Dm755 packaging/linux/launcher.sh "$STAGE/ledger"
install -Dm644 README.md "$STAGE/README.md"
install -Dm644 LICENSE "$STAGE/LICENSE"
install -Dm755 packaging/linux/install.sh "$STAGE/install.sh"
install -Dm644 packaging/ledger.svg "$STAGE/ledger.svg"

if [ -f packaging/ledger-256.png ]; then
  install -Dm644 packaging/ledger-256.png "$STAGE/ledger.png"
elif command -v rsvg-convert >/dev/null 2>&1; then
  rsvg-convert -w 256 -h 256 packaging/ledger.svg -o "$STAGE/ledger.png"
elif command -v magick >/dev/null 2>&1; then
  magick -background none packaging/ledger.svg -resize 256x256 "$STAGE/ledger.png"
else
  echo "error: packaging/ledger-256.png is missing and no SVG rasterizer is available" >&2
  exit 1
fi

# The desktop entry in the tarball launches the binary from PATH. The Nix
# package rewrites __OUT__ to its own store path instead.
sed 's|__OUT__/bin/ledger|ledger|g' packaging/ledger.desktop \
  > "$STAGE/com.ledger.Ledger.desktop"

# Reproducible archive: stable ordering and timestamps.
tar \
  --sort=name \
  --mtime='UTC 2020-01-01' \
  --owner=0 \
  --group=0 \
  --numeric-owner \
  -czf "$ARCHIVE" \
  -C dist "$STAGE_NAME"

(
  cd dist
  sha256sum "$STAGE_NAME.tar.gz" > "$STAGE_NAME.tar.gz.sha256"
)

echo "Packaged: $ROOT/$ARCHIVE"
echo "Checksum: $ROOT/$ARCHIVE.sha256"
