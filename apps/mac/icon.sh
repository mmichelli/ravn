#!/usr/bin/env bash
# Draw the Mac icon again after a change to packaging/no.michelli.Ravn.svg: the raven on the rounded
# square macOS gives every app.  Needs rsvg-convert; the result is kept, so that a build does not.
set -euo pipefail
cd "$(dirname "$0")/../.."
raven=$(sed -e 's/<svg [^>]*>//' -e 's/<\/svg>//' packaging/no.michelli.Ravn.svg)
rsvg-convert -w 1024 -h 1024 -o apps/mac/ravn-1024.png <<SVG
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
<rect x="100" y="100" width="824" height="824" rx="185" fill="${1:-#F5F5F2}"/>
<g transform="translate(512 512) scale(.74) translate(-503 -520)">$raven</g>
</svg>
SVG
