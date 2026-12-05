#!/bin/sh
# Launcher for the Ledger Linux release.
#
# Ledger's GUI stack (winit/iced) loads libwayland-client and libxkbcommon at
# runtime. Generic distributions keep them in the normal loader path, but
# NixOS keeps packages in the Nix store and does not put them in /usr/lib.
# When a NixOS system is detected, add the needed store libraries to the
# loader path so the prebuilt binary can start.
set -eu

HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

add_dir() {
  [ -d "$1" ] || return 0
  # Prefer runtime outputs; -dev entries only add duplicate .so symlinks.
  case "$1" in *-dev/*) return 0 ;; esac
  case ":${LD_LIBRARY_PATH:-}:" in
    *":$1:"*) ;;
    *) LD_LIBRARY_PATH="$1${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" ;;
  esac
}

is_nixos() {
  [ -e /etc/NIXOS ] || [ -e /run/current-system ]
}

if is_nixos && [ -d /nix/store ] && [ -z "${LEDGER_SKIP_NIX_WRAP:-}" ]; then
  for dir in \
    /nix/store/*-libxkbcommon-[0-9]*/lib \
    /nix/store/*-wayland-[0-9]*/lib \
    /nix/store/*-wayland-protocols-[0-9]*/lib \
    /nix/store/*-fontconfig-[0-9]*/lib \
    /nix/store/*-freetype-[0-9]*/lib \
    /nix/store/*-libglvnd-[0-9]*/lib \
    /nix/store/*-vulkan-loader-[0-9]*/lib \
    /nix/store/*-libx11-[0-9]*/lib \
    /nix/store/*-libxcb-[0-9]*/lib \
    /nix/store/*-libxcursor-[0-9]*/lib \
    /nix/store/*-libxi-[0-9]*/lib \
    /nix/store/*-libxrandr-[0-9]*/lib
  do
    add_dir "$dir"
  done

  if [ -z "${XKB_CONFIG_ROOT:-}" ]; then
    for dir in /nix/store/*-xkeyboard-config-[0-9]*/share/X11/xkb; do
      [ -d "$dir" ] && XKB_CONFIG_ROOT="$dir"
    done
  fi
fi

# Only export when set; an empty XKB_CONFIG_ROOT would point xkbcommon at the
# wrong place on distributions that keep the data in /usr/share.
if [ -n "${LD_LIBRARY_PATH:-}" ]; then
  export LD_LIBRARY_PATH
fi
if [ -n "${XKB_CONFIG_ROOT:-}" ]; then
  export XKB_CONFIG_ROOT
fi

# nix-ld runs unpatched binaries through its own loader; it reads
# NIX_LD_LIBRARY_PATH. Keep both variables in sync when we can.
if [ -n "${NIX_LD:-}" ] && [ -n "${LD_LIBRARY_PATH:-}" ]; then
  export NIX_LD_LIBRARY_PATH="${NIX_LD_LIBRARY_PATH:+$NIX_LD_LIBRARY_PATH:}$LD_LIBRARY_PATH"
fi

exec "$HERE/ledger-bin" "$@"
