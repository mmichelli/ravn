#!/usr/bin/env bash
# Build "Ravn.app" from the Swift package, the Rust core service and the engine.
# Run on a Mac with Xcode, Rust and CMake installed, from the repository root:
#   apps/mac/make-app.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --release -p ravn-service -p ravn-engine
swift build -c release --package-path apps/mac
APP="target/Ravn.app/Contents"
rm -rf target/Ravn.app; mkdir -p "$APP/MacOS" "$APP/Resources"
# The title's font, with the licence it has to travel with.
cp -R packaging/fonts "$APP/Resources/"
for text in LICENSE THIRD-PARTY.md; do if [ -f $text ]; then cp $text "$APP/Resources/"; fi; done
# The icon, in the sizes macOS wants (drawn by apps/mac/icon.sh).
ICONS=target/Ravn.iconset; rm -rf "$ICONS"; mkdir -p "$ICONS"
for s in 16 32 128 256 512; do
  sips -z $s $s apps/mac/ravn-1024.png --out "$ICONS/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) apps/mac/ravn-1024.png --out "$ICONS/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONS" -o "$APP/Resources/Ravn.icns"
cp apps/mac/.build/release/Ravn "$APP/MacOS/Ravn"
# The engine finds its libraries next to itself (.cargo/config.toml).
cp target/release/ravn-service target/release/ravn-engine target/release/*.dylib "$APP/MacOS/"
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
sed "s/VERSION/$VERSION/" apps/mac/Info.plist > "$APP/Info.plist"
plutil -lint "$APP/Info.plist"
codesign --force --deep -s - target/Ravn.app
echo "Built target/Ravn.app"
# A disk image to hand out: open it and drag the app to Applications.
DMG=target/dmg; rm -rf "$DMG" target/Ravn.dmg; mkdir -p "$DMG"
cp -R target/Ravn.app "$DMG/"; ln -s /Applications "$DMG/Applications"
hdiutil create -quiet -volname "Ravn" -srcfolder "$DMG" -ov -format UDZO target/Ravn.dmg
echo "Built target/Ravn.dmg"
