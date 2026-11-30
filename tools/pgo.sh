#!/usr/bin/env bash
# Profile-guided build of s4play: instrument, record a scripted match, rebuild with the profile.
#   tools/pgo.sh [game dir]        (default: extracted/s4)
# The profile says which branches the game takes; the binary stays generic x86-64.
# PGO_SECONDS, PGO_CLICKS and PGO_RESOLUTION tune the recording.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v llvm-profdata >/dev/null || { echo "llvm-profdata is missing (package: llvm)" >&2; exit 1; }
game=${1:-extracted/s4}
host=$(rustc -vV | sed -n 's/host: //p')
dir=target-pgo
data=$dir/pgo-data
rm -rf "$dir"
mkdir -p "$data"

echo "== instrumenting =="
CARGO_TARGET_DIR=$PWD/$dir RUSTFLAGS="-Cprofile-generate=$PWD/$data" \
    cargo build --release --target "$host" -p s4-play

echo "== recording (${PGO_SECONDS:-100}s, ${PGO_RESOLUTION:-3840x2160}) =="
for try in 1 2 3; do
    tools/headless.sh env \
        S4_NO_AUDIO=1 S4_SKIP_VIDEOS=1 \
        S4_AUTOCLICK="${PGO_CLICKS:-631,219@6;548,419@12;702,547@18;702,547@24;702,547@30}" \
        S4_EXIT_AFTER="${PGO_SECONDS:-100}" \
        timeout 240 "$PWD/$dir/$host/release/s4play" "$game" --resolution "${PGO_RESOLUTION:-3840x2160}" >/dev/null 2>&1 || true
    # Quitting crashes sometimes in SDL's teardown before the exit-time profile write; a retry has the code cached.
    if llvm-profdata merge -o "$data/merged.profdata" "$data"/*.profraw 2>/dev/null; then
        break
    fi
    rm -f "$data"/*.profraw
    if [[ $try -lt 3 ]]; then echo "the profile was not written, retrying"; fi
done
[[ -f "$data/merged.profdata" ]] || { echo "no usable profile after 3 tries" >&2; exit 1; }

echo "== rebuilding with the profile =="
CARGO_TARGET_DIR=$PWD/$dir RUSTFLAGS="-Cprofile-use=$PWD/$data/merged.profdata" \
    cargo build --release --target "$host" -p s4-play
echo "$PWD/$dir/$host/release/s4play"
