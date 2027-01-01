#!/bin/bash
# Renders the demo to pictures, and to a clip if asked. Fixed steps, same result every time.
#   scripts/render.sh <outdir> [WxH] [--style=plain] [--scene=fight|lineup|sheet] [--fill=0..1]
#                     [--times=1.2,3.4 | --from=0 --to=8] [--fps=60] [--mp4=file] [--sheet=file.png [--cols=8]]
# One render at a time on this machine (lock file; LOCK=file to take another one, LP_NUM_THREADS=2 to share the processor). Fails unless Forward+ runs on Vulkan. Standing still for 300 s ends it.
# Set LIB to a built .so to draw with that instead of target/release (PROFILE changes the folder).
set -uo pipefail
OUT=$(realpath -m "$1"); shift; RES=1280x720; [[ ${1:-} =~ ^[0-9]+x[0-9]+$ ]] && { RES=$1; shift; }
ROOT=$(cd "$(dirname "$0")/.." && pwd); LIB=${LIB:-${CARGO_TARGET_DIR:-$ROOT/target}/${PROFILE:-release}/libgutterglow_client.so}
FPS=60; MP4=; SHEET=; COLS=8; ARGS=()
for a in "$@"; do case $a in --fps=*) FPS=${a#*=}; ARGS+=("$a");; --mp4=*) MP4=${a#*=};; --sheet=*) SHEET=${a#*=};; --cols=*) COLS=${a#*=};; *) ARGS+=("$a");; esac; done
mkdir -p "$OUT" "$ROOT/godot/bin" "$ROOT/godot/.godot"; find "$OUT" -maxdepth 1 -name 'f??????.png' -delete
exec 9>"${LOCK:-/tmp/brawler.render}"; flock 9
cmp -s "$LIB" "$ROOT/godot/bin/libgutterglow_client.so" || { cp "$LIB" "$ROOT/godot/bin/.new.$$" && mv "$ROOT/godot/bin/.new.$$" "$ROOT/godot/bin/libgutterglow_client.so"; } || exit 1  # never into a file that runs
export VK_ICD_FILENAMES=${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}
[ -f "$ROOT/godot/.godot/extension_list.cfg" ] || echo "res://gutterglow.gdextension" >"$ROOT/godot/.godot/extension_list.cfg"
LOG=$(mktemp); setsid xvfb-run -a -s "-screen 0 2560x1440x24" godot --path "$ROOT/godot" --rendering-method forward_plus --rendering-driver vulkan --resolution "$RES" \
  --fixed-fps "$FPS" --disable-vsync --audio-driver Dummy -- --out="$OUT" "${ARGS[@]}" >"$LOG" 2>&1 9>&- &
PID=$!; trap 'kill -KILL -- -$PID 2>/dev/null; rm -f "$LOG"' EXIT INT TERM; LAST=; BEAT=$SECONDS
while kill -0 $PID 2>/dev/null; do
  NOW=$(ls "$OUT" | wc -l); [ "$NOW" != "$LAST" ] && { LAST=$NOW; BEAT=$SECONDS; }
  grep -q "\[panic" "$LOG" && { sleep 1; echo "render.sh: panic, killed"; kill -KILL -- -$PID; break; }
  [ $((SECONDS-BEAT)) -gt 300 ] && { echo "render.sh: stands still, killed"; kill -KILL -- -$PID; break; }; sleep 0.3
done
wait $PID; RC=$?
grep -vE '^$|Godot Engine|Vulkan 1|leaked|Leaked|at: cleanup|still in use|at: clear|PagedAllocator|Initialize godot-rust' "$LOG" | head -${LOGLINES:-40}
grep -q '^renderer: forward_plus vulkan' "$LOG" || { echo "render.sh: Forward+ on Vulkan did not run"; exit 4; }
[ $RC = 0 ] && grep -qE 'SCRIPT ERROR|SHADER ERROR|panicked' "$LOG" && RC=3
[ $RC = 0 ] && ! ls "$OUT"/f000000.png >/dev/null 2>&1 && { echo "render.sh: no pictures"; RC=6; }
[ $RC = 0 ] && [ -n "$MP4" ] && { ffmpeg -nostdin -y -loglevel error -framerate "$FPS" -i "$OUT/f%06d.png" -c:v libx264 -preset slow -crf 16 -pix_fmt yuv420p -movflags +faststart "$MP4"; RC=$?; }
[ $RC = 0 ] && [ -n "$SHEET" ] && { N=$(ls "$OUT"/f??????.png | wc -l); ffmpeg -nostdin -y -loglevel error -i "$OUT/f%06d.png" -vf "tile=${COLS}x$(((N+COLS-1)/COLS))" -frames:v 1 "$SHEET"; RC=$?; }
exit $RC
