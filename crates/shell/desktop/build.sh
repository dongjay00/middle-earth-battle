#!/bin/sh
# Builds the desktop app for this computer into target/desktop, signed for the updater:
#   middle-earth-battle-<version>-<system>        what the updater fetches (with .sig)
#   middle-earth-battle-<version>-macos-arm64.zip the .app, for the first installation (macOS)
# Put all of them in the GitHub release.
set -e
cd "$(dirname "$0")/../../.."
KEY="${MEB_UPDATE_KEY:-$HOME/.config/middle-earth-battle/update.key}"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
OUT=target/desktop
rm -rf "$OUT" && mkdir -p "$OUT"
cargo build --release -p meb-shell --bin middle-earth-battle
case "$(uname -s)" in
  Darwin) N="middle-earth-battle-$V-macos-arm64"; BIN=target/release/middle-earth-battle ;;
  Linux) N="middle-earth-battle-$V-linux-x64"; BIN=target/release/middle-earth-battle ;;
  *) N="middle-earth-battle-$V-windows-x64.exe"; BIN=target/release/middle-earth-battle.exe ;;
esac
cp "$BIN" "$OUT/$N"
if [ "$(uname -s)" = Darwin ]; then
  APP="$OUT/가운데땅 전투.app/Contents"
  mkdir -p "$APP/MacOS" "$APP/Resources" "$OUT/icon.iconset"
  cp "$BIN" "$APP/MacOS/middle-earth-battle"
  for s in 16 32 128 256 512; do
    sips -z $s $s apps/mobile/assets/icon.png --out "$OUT/icon.iconset/icon_${s}x$s.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) apps/mobile/assets/icon.png --out "$OUT/icon.iconset/icon_${s}x$s@2x.png" >/dev/null
  done
  iconutil -c icns "$OUT/icon.iconset" -o "$APP/Resources/icon.icns" && rm -r "$OUT/icon.iconset"
  cat > "$APP/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>com.dongjay.middleearthbattle.desktop</string>
  <key>CFBundleName</key><string>가운데땅 전투</string>
  <key>CFBundleExecutable</key><string>middle-earth-battle</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${V%%-*}</string>
  <key>CFBundleVersion</key><string>${V%%-*}</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.card-games</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
  ditto -c -k --keepParent "$OUT/가운데땅 전투.app" "$OUT/$N.zip"
fi
if [ -f "$KEY" ]; then cargo run -q --profile fast -p meb-shell --example sign -- "$KEY" "$V" "$OUT/$N"
else echo "no key at $KEY: not signed, so installed apps will not update to this" >&2; fi
ls -l "$OUT"
