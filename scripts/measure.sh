#!/bin/bash
# How fast the window is with ten hours of transcript: to open it, and from a key to the screen.
#   scripts/measure.sh FILE.ravn     (RAVN_APP: the app, a release build)
set -eu
cd "$(dirname "$0")/.."
export RAVN_MEASURE=1
D=scripts/drive.sh; out=target/drive/app.log
$D stop; sleep 0.5; $D start; WAIT=6 $D run "$1"
for at in "500 200" "600 400"; do $D click $at; wtype=1 $D type "the quick brown fox jumps over"; $D key -k BackSpace; $D wheel 500 400 60; done
$D key -k Tab; $D type "while it plays, typing goes on as before"; $D key -k Tab
command grep opened "$out"
command grep "^typed" "$out" | sort -k2 -n | awk '{ a[NR] = $2 } END { print NR " keys: half within " a[int((NR + 1) / 2)] " ms, 95 % within " a[int(NR * 0.95)] " ms, the slowest " a[NR] " ms" }'
