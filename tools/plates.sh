#!/bin/bash
# Paints the plates of the `drawn` style and packs them: crates/drawn/src/plates.rs -> godot/assets/drawn/*.webp
set -euo pipefail
cd "$(dirname "$0")/.."; T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
cargo run --release -q -p gutterglow-drawn --bin plates -- "$T" "$@"
mkdir -p godot/assets/drawn
for f in "$T"/*.png; do ffmpeg -nostdin -y -loglevel error -i "$f" -c:v libwebp -quality 86 -compression_level 5 "godot/assets/drawn/$(basename "$f" .png).webp"; done
