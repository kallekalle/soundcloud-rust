#!/bin/sh
set -eu
cd "$(dirname "$0")"
app=dist/SoundCloud.app/Contents
mkdir -p "$app/MacOS" "$app/Resources" build
export MACOSX_DEPLOYMENT_TARGET=12.0
clang -Oz -fobjc-arc -Wall -c src/app.m -o build/app.o
rustc src/mac.rs --edition 2021 -C opt-level=z -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols \
  -C link-arg=build/app.o -l framework=Cocoa -l framework=WebKit -o "$app/MacOS/SoundCloud"
cp assets/icon.icns assets/*.png "$app/Resources/"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>SoundCloud</string>
<key>CFBundleIdentifier</key><string>com.kallekalle.soundcloud-rust</string>
<key>CFBundleIconFile</key><string>icon.icns</string>
<key>CFBundleName</key><string>SoundCloud</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.2</string>
<key>CFBundleVersion</key><string>3</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - dist/SoundCloud.app
codesign -v --strict dist/SoundCloud.app
SC_CHECK_FILTERS=1 "$app/MacOS/SoundCloud"
