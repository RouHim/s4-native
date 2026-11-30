#!/usr/bin/env bash
# Build the iced launcher for this host (dynamic X11/Wayland via winit; see docs/BUILDING.md).
set -euo pipefail
cd "$(dirname "$0")/.."
host=$(rustc -vV | sed -n 's/host: //p')
cargo build --release --target "$host" -p s4-launcher "$@"
bin="target/$host/release/s4launch"
[[ -x "$bin" ]] || { echo "not built: $bin" >&2; exit 1; }
echo "$bin"
