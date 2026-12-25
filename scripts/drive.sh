#!/bin/bash
# Drive the real app in a screen of its own, away from the desktop: sway without a monitor.
#   scripts/drive.sh start [WIDTHxHEIGHT]    scripts/drive.sh run FILE…    scripts/drive.sh key -M ctrl f
#   scripts/drive.sh type "text"   click X Y [273]   wheel X Y STEPS   shot NAME   stop
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
out=${RAVN_DRIVE:-$here/target/drive}
mkdir -p "$out"
export XDG_RUNTIME_DIR=$out/run
mkdir -p -m 700 "$XDG_RUNTIME_DIR"
sock() { command ls "$XDG_RUNTIME_DIR" | command grep -E "^sway-ipc.*sock$" | head -1; }
export WAYLAND_DISPLAY=wayland-1
do=$1; shift
case $do in
start)
  printf 'output HEADLESS-1 resolution %s\noutput * bg #20242c solid_color\ndefault_border none\nxwayland disable\n' "${1:-1100x800}" > "$out/sway"
  env -u DISPLAY -u SWAYSOCK -u HYPRLAND_INSTANCE_SIGNATURE WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman \
    setsid sway -c "$out/sway" > "$out/sway.log" 2>&1 < /dev/null &
  echo $! > "$out/sway.pid"
  size=${1:-1100x800}
  for _ in $(seq 50); do
    if [ -n "$(sock)" ] && [ -S "$XDG_RUNTIME_DIR/wayland-1" ]; then
      rm -f "$out/mouse"; mkfifo "$out/mouse"
      setsid "$here/target/mouse/release/mouse" "${size%x*}" "${size#*x}" <> "$out/mouse" > "$out/mouse.log" 2>&1 &
      echo $! > "$out/mouse.pid"
      exit 0
    fi
    sleep 0.1
  done
  tail -5 "$out/sway.log"; exit 1 ;;
run)
  env -u DISPLAY GDK_BACKEND=wayland GSK_RENDERER=cairo GTK_A11Y=none RAVN_DATA="${RAVN_DATA:-$out/data}" setsid dbus-run-session -- "${RAVN_APP:-$here/target/debug/ravn}" "$@" > "$out/app.log" 2>&1 < /dev/null &
  echo $! > "$out/app.pid"; sleep "${WAIT:-2}" ;;
key) wtype -s 150 "$@"; sleep 0.25 ;;
type) wtype -s 150 "$1"; sleep 0.25 ;;
# 272 is the left button, 273 the right.
click) for step in "move $1 $2" "down ${3:-272}" "up ${3:-272}"; do echo "$step" > "$out/mouse"; sleep 0.08; done; sleep 0.35 ;;
wheel) echo "move $1 $2" > "$out/mouse"; echo "wheel $3" > "$out/mouse"; sleep 0.35 ;;
shot) grim "$out/$1.png" ;;
quit) kill -TERM -- "-$(cat "$out/app.pid")" 2> /dev/null || true ;;
stop) kill -TERM -- "-$(cat "$out/app.pid")" "-$(cat "$out/sway.pid")" "-$(cat "$out/mouse.pid")" 2> /dev/null || true ;;
esac
