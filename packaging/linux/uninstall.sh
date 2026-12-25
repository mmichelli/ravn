#!/usr/bin/env bash
# Remove Ravn.  Transcripts and recordings are left where they are.
set -euo pipefail
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
ID=no.michelli.Ravn
rm -rf "$HOME/.local/lib/ravn"
rm -f "$HOME/.local/bin/ravn" "$DATA/applications/$ID.desktop" "$DATA/icons/hicolor/scalable/apps/$ID.svg" "$DATA/mime/packages/$ID.xml"
command -v update-desktop-database >/dev/null && update-desktop-database "$DATA/applications" 2>/dev/null || true
command -v update-mime-database >/dev/null && update-mime-database "$DATA/mime" 2>/dev/null || true
echo "Removed Ravn. Your transcripts are beside their recordings, untouched."
echo "The speech models, settings and earlier versions of transcripts are kept. To remove them too, delete:"
echo "  $DATA/ravn"
