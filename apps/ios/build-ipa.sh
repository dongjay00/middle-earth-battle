#!/bin/sh
# Builds an UNSIGNED IPA into apps/ios/build:
#   build-ipa.sh           a trial that installs beside the released app
#   build-ipa.sh release   the real one, which updates 1.x and keeps its data
# Install it with AltStore, SideStore or Sideloadly, which sign it with your own (free) Apple ID for 7 days.
# With an Apple account set up in Xcode, running the project from Xcode is easier (see Config.xcconfig).
set -e
cd "$(dirname "$0")"
V=$(sed -n 's/^version = "\(.*\)"/\1/p' ../../Cargo.toml | head -1)
N="${V%%-*}"
# 2.1.3 → 20103, as on Android
CODE=$(echo "$N" | awk -F. '{ print $1 * 10000 + $2 * 100 + $3 }')
if [ "$1" = release ]; then
  OUT="middle-earth-battle-$V-unsigned.ipa"; ID=com.dongjay.middleearthbattle; NAME="가운데땅 전투"
else
  OUT=middle-earth-battle-2-unsigned.ipa; ID=com.dongjay.middleearthbattle.trial; NAME="가운데땅 2.0 시험"
fi
xcodebuild -project MiddleEarthBattle.xcodeproj -scheme MiddleEarthBattle -configuration Release -destination 'generic/platform=iOS' \
  -derivedDataPath build/device CODE_SIGNING_ALLOWED=NO -quiet \
  PRODUCT_BUNDLE_IDENTIFIER="$ID" APP_NAME="$NAME" MARKETING_VERSION="$N" CURRENT_PROJECT_VERSION="$CODE" build
cd build
rm -rf ipa && mkdir -p ipa/Payload
cp -R device/Build/Products/Release-iphoneos/MiddleEarthBattle.app ipa/Payload/
rm -f "$OUT"
(cd ipa && zip -qry "../$OUT" Payload)
rm -rf ipa
echo "built apps/ios/build/$OUT"
