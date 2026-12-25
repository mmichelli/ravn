#!/bin/bash
# How fast the window is with ten hours of transcript: to open it, and from a key to the screen.
#   scripts/measure.sh FILE.ravn     (RAVN_APP: the app, a release build; FIND=1: also with the find bar open)
set -eu
cd "$(dirname "$0")/.."
export RAVN_MEASURE=1
D=scripts/drive.sh; out=${RAVN_DRIVE:-target/drive}/app.log
$D stop; sleep 0.5; $D start; WAIT=6 $D run "$1"
for at in "500 200" "600 400"; do $D click $at; wtype=1 $D type "the quick brown fox jumps over"; $D key -k BackSpace; $D wheel 500 400 60; done
$D key -k Tab; $D type "while it plays, typing goes on as before"; $D key -k Tab
[ -z "${FIND:-}" ] || { $D key -M ctrl f; $D type er; $D click 600 400; $D type "the quick brown fox jumps over the lazy dog"; $D wheel 500 400 60; $D click 600 400; $D type "and once more"; }
command grep opened "$out"
for p in $(pgrep -g "$(cat "${RAVN_DRIVE:-target/drive}/app.pid")" -x ravn); do echo "$(awk '/VmHWM/{print int($2/1024)}' "/proc/$p/status") MB at most"; echo "$(awk '{print ($14+$15)*10}' "/proc/$p/stat") ms of the processor in all"; done
for what in typed worked copied; do command grep "^$what" "$out" | sort -k2 -n | awk -v what=$what '{ a[NR] = $2 } END { if (NR) print what, NR " times: half within " a[int((NR + 1) / 2)] " ms, 95 % within " a[int(NR * 0.95 + 0.5)] " ms, the slowest " a[NR] " ms" }'; done
