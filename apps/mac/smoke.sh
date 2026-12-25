#!/usr/bin/env bash
# The app as somebody uses it, on a Mac nobody uses: opens a transcript, types into it, and looks at
# what was saved.  Pictures go to the folder it is started in.  From the repository root:  apps/mac/smoke.sh
set -euo pipefail
APP="$PWD/target/Ravn.app"; TALK=/tmp/ravn-talk
shot() { screencapture -x "mac-$1.png" || true; }
keys() { osascript -e 'tell application "System Events"' "$@" -e 'end tell'; }
dark() { osascript -e "tell application \"System Events\" to tell appearance preferences to set dark mode to $1"; }
gone() { for _ in $(seq 20); do pgrep -x Ravn >/dev/null || return 0; sleep 0.5; done; echo "Ravn did not quit"; return 1; }
# What the file says once it has been saved.
saved() {
  for _ in $(seq 20); do if grep -qF -- "$1" "$TALK/interview.ravn"; then echo "saved: $1"; return 0; fi; sleep 1; done
  echo "not saved: $1"; shot failed; cat "$TALK/interview.ravn"; return 1
}
rm -rf "$TALK"; python3 "$(dirname "$0")/seed.py" "$TALK"

open -a "$APP"; sleep 6; pgrep -x Ravn; shot start
keys -e 'keystroke "q" using command down'; gone

# As from the Finder.  The cursor is at the start.
open -a "$APP" "$TALK/interview.ravn"; sleep 6; shot transcript
keys -e 'keystroke "Hello! "'
saved '"Hello! Thank you for coming, Ola.'
# A line break makes a turn, and undo takes it back: both are the core's.
keys -e 'key code 36'; sleep 1
keys -e 'keystroke "Quick "'
saved '"Quick Thank you'
keys -e 'keystroke "zz"' -e 'delay 1' -e 'keystroke "z" using command down'; sleep 1; shot typed
keys -e 'key code 48'; sleep 2; shot playing
keys -e 'keystroke "f" using command down' -e 'delay 1' -e 'keystroke "Isaksen"'; sleep 2; shot find
# Styling comes with a selection, and is the core's: it is in the file.
keys -e 'key code 53' -e 'delay 1' -e 'keystroke "a" using command down' -e 'delay 1' -e 'keystroke "b" using command down'; sleep 1; shot style
saved '"bold"'
keys -e 'key code 124' -e 'delay 1' -e 'keystroke "t" using command down'; sleep 2; shot timing
# Found by typing, and done once the list has gone.
keys -e 'key code 53' -e 'delay 1' -e 'keystroke "p" using {command down, shift down}' -e 'delay 1' -e 'keystroke "text style"'; sleep 1; shot commands
keys -e 'key code 36'; sleep 2; shot dress
keys -e 'key code 53' -e 'delay 1' -e 'keystroke "e" using command down'; sleep 2; shot export
keys -e 'key code 53' -e 'delay 1' -e 'keystroke "k" using command down'; sleep 2; shot who
keys -e 'key code 53' -e 'delay 1' -e 'key code 122'; sleep 2; shot keys
keys -e 'keystroke "w" using command down' -e 'delay 1' -e 'keystroke "," using command down'; sleep 2; shot settings
keys -e 'keystroke "w" using command down'; sleep 1
dark true; sleep 2; shot dark; dark false
# A text from elsewhere, as if dropped on the app: it is saved beside itself, and is left as it was.
printf 'Kari: We met in November.\nOla: It was dark.\nKari: And cold?\n' > "$TALK/notes.txt"
open -a "$APP" "$TALK/notes.txt"; sleep 4; shot import
keys -e 'keystroke "Imported "'; sleep 4
grep -q 'Imported We met' "$TALK/notes.ravn"; grep -q '^Kari: We met' "$TALK/notes.txt"
keys -e 'keystroke "w" using command down'; sleep 2
# Quitting waits for what was typed last.
keys -e 'keystroke "Last "' -e 'keystroke "q" using command down'; gone
saved 'Last '
