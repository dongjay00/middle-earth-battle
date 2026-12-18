#!/bin/sh
# Builds the signed Android release APK:  sh scripts/build-android-release.sh
# Output: apps/mobile/dist/middle-earth-battle-<version>.apk (arm64; every Android phone from the last ~8 years)
#
# Signing key: ~/.config/middle-earth-battle/release.jks with keystore.properties beside it (storeFile, alias,
# password). It lives outside the repository on purpose. BACK IT UP: Android only installs an update over an
# existing install when it is signed with the same key.
set -e
cd "$(dirname "$0")/.."
KEYDIR="$HOME/.config/middle-earth-battle"
PROPS="$KEYDIR/keystore.properties"
[ -f "$PROPS" ] || { echo "missing $PROPS (see the comment at the top of this script)"; exit 1; }
STORE=$(grep '^storeFile=' "$PROPS" | cut -d= -f2-)
ALIAS=$(grep '^alias=' "$PROPS" | cut -d= -f2-)
PASS=$(grep '^password=' "$PROPS" | cut -d= -f2-)
VERSION=$(node -p "require('./app.json').expo.version")

export JAVA_HOME="${JAVA_HOME_17:-$(/usr/libexec/java_home -v 17)}"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
BT="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)"

npx expo prebuild --platform android --no-install
(cd android && ./gradlew assembleRelease -PreactNativeArchitectures=arm64-v8a)

mkdir -p dist
"$BT/zipalign" -f -p 4 android/app/build/outputs/apk/release/app-release.apk dist/aligned.apk
"$BT/apksigner" sign --ks "$STORE" --ks-key-alias "$ALIAS" --ks-pass "pass:$PASS" --key-pass "pass:$PASS" \
  --out "dist/middle-earth-battle-$VERSION.apk" dist/aligned.apk
rm dist/aligned.apk
"$BT/apksigner" verify "dist/middle-earth-battle-$VERSION.apk"
echo "built dist/middle-earth-battle-$VERSION.apk"
