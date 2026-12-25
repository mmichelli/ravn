#!/bin/sh
# Make ravn.ico from the drawing, in the sizes Windows asks for.  Run it again when the drawing changes.
set -e
cd "$(dirname "$0")"
to=$(mktemp -d)
trap 'rm -r "$to"' EXIT
for n in 16 20 24 32 40 48 64 256; do rsvg-convert -w $n -h $n ../no.michelli.Ravn.svg -o "$to/$n.png"; done
magick "$to/16.png" "$to/20.png" "$to/24.png" "$to/32.png" "$to/40.png" "$to/48.png" "$to/64.png" "$to/256.png" ravn.ico
