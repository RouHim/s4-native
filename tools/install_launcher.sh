#!/usr/bin/env bash
# Install the iced launcher (binary, original icon and desktop entry) under PREFIX.
#
#   tools/install_launcher.sh [--no-build]
#
# PREFIX defaults to ~/.local. The launcher itself stays dynamic: iced/winit load
# the system X11/Wayland libraries at run time.
set -euo pipefail
cd "$(dirname "$0")/.."

build=1
for a in "$@"; do
    case "$a" in
        --no-build) build=0 ;;
        -h|--help) sed -n '2,8p' "$0"; exit 0 ;;
        *) echo "unknown option $a (see --help)" >&2; exit 2 ;;
    esac
done

prefix="${PREFIX:-$HOME/.local}"
(( build )) && tools/build_launcher.sh >/dev/null
host=$(rustc -vV | sed -n 's/host: //p')
bin="target/$host/release/s4launch"
[[ -x "$bin" ]] || { echo "not built: $bin (run tools/build_launcher.sh)" >&2; exit 1; }

install -Dm755 "$bin" "$prefix/bin/s4launch"
install -Dm644 s4/launcher/assets/s4launch.png "$prefix/share/icons/hicolor/128x128/apps/s4launch.png"
install -Dm644 s4/launcher/assets/s4launch.desktop "$prefix/share/applications/s4launch.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$prefix/share/applications" >/dev/null 2>&1 || true

echo "installed:"
echo "  $prefix/bin/s4launch"
echo "  $prefix/share/applications/s4launch.desktop"
echo "  $prefix/share/icons/hicolor/128x128/apps/s4launch.png"
echo "Run 's4launch' (make sure $prefix/bin is on PATH)."
