#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
APP=dist/UNWRAPMYTEXTURE.app
rm -rf dist
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/unwrapmytexture" target/x86_64-apple-darwin/release/unwrapmytexture target/aarch64-apple-darwin/release/unwrapmytexture
IS=dist/icon.iconset
mkdir -p "$IS"
for s in 16 32 128 256 512; do
  sips -z $s $s assets/icon_1024.png --out "$IS/icon_${s}x${s}.png" >/dev/null
  sips -z $((s*2)) $((s*2)) assets/icon_1024.png --out "$IS/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$IS" -o "$APP/Contents/Resources/icon.icns"
rm -rf "$IS"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>CFBundleName</key><string>UNWRAPMYTEXTURE</string>
<key>CFBundleDisplayName</key><string>UNWRAPMYTEXTURE</string>
<key>CFBundleExecutable</key><string>unwrapmytexture</string>
<key>CFBundleIdentifier</key><string>io.github.shubhayu15.unwrapmytexture</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.05</string>
<key>CFBundleVersion</key><string>1.0.50</string>
<key>LSMinimumSystemVersion</key><string>11.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --deep --sign - "$APP"
ditto -c -k --keepParent "$APP" dist/UNWRAPMYTEXTURE-macos-universal.zip
echo "Done: dist/UNWRAPMYTEXTURE.app and dist/UNWRAPMYTEXTURE-macos-universal.zip"
