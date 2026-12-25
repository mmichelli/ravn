#!/usr/bin/env bash
# Install Ravn for this user; no root needed.  It says at the end if something is missing that it uses.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
LIB="$HOME/.local/lib/ravn"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
ID=no.michelli.Ravn
mkdir -p "$HOME/.local/lib" "$HOME/.local/bin" "$DATA/applications" "$DATA/mime/packages" "$DATA/icons/hicolor/scalable/apps"
# Put together aside, so that an install that fails half way leaves the version that was there.
rm -rf "$LIB.new" && mkdir "$LIB.new"
install -m755 "$HERE/ravn" "$HERE/ravn-engine" "$HERE/uninstall.sh" "$LIB.new/"
install -m644 "$HERE"/*.so "$HERE/LICENSE" "$HERE/THIRD-PARTY.md" "$LIB.new/"
rm -rf "$LIB.old"
if [ -d "$LIB" ]; then mv "$LIB" "$LIB.old"; fi
mv "$LIB.new" "$LIB"
rm -rf "$LIB.old"
ln -sf "$LIB/ravn" "$HOME/.local/bin/ravn"
install -m644 "$HERE/$ID.svg" "$DATA/icons/hicolor/scalable/apps/$ID.svg"
install -m644 "$HERE/$ID.xml" "$DATA/mime/packages/$ID.xml"
sed "s|^Exec=.*|Exec=\"$LIB/ravn\" %F|" "$HERE/$ID.desktop" > "$DATA/applications/$ID.desktop"
command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" 2>/dev/null || true
command -v update-mime-database >/dev/null && update-mime-database "$DATA/mime" 2>/dev/null || true
if ldd "$LIB/ravn" | grep -q "not found"; then
  echo "Ravn is in place, but this computer lacks what its window needs (GTK 4.14, libadwaita 1.5 and GStreamer, as on Ubuntu 24.04):"
  ldd "$LIB/ravn" | awk '/not found/ { print "  " $1 }'
  exit 1
fi
echo "Installed. Start Ravn from your applications, or run: $HOME/.local/bin/ravn"
# What plays the recordings: common, but not everywhere.
if command -v gst-inspect-1.0 >/dev/null; then
  for part in playbin scaletempo avdec_aac; do
    gst-inspect-1.0 --exists "$part" || echo "To play every kind of recording Ravn also uses GStreamer's plug-ins: good and libav. $part is missing."
  done
fi
echo "Before the first recording Ravn asks to download its speech models, once."
echo "To remove it: $LIB/uninstall.sh"
