#!/bin/sh
# Builds an UNSIGNED IPA: apps/ios/build/middle-earth-battle-2-unsigned.ipa
# Install it with AltStore, SideStore or Sideloadly, which sign it with your own (free) Apple ID for 7 days.
# With an Apple account set up in Xcode, running the project from Xcode is easier (see Config.xcconfig).
set -e
cd "$(dirname "$0")"
xcodebuild -project MiddleEarthBattle.xcodeproj -scheme MiddleEarthBattle -configuration Release -destination 'generic/platform=iOS' \
  -derivedDataPath build/device CODE_SIGNING_ALLOWED=NO -quiet build
cd build
rm -rf ipa && mkdir -p ipa/Payload
cp -R device/Build/Products/Release-iphoneos/MiddleEarthBattle.app ipa/Payload/
rm -f middle-earth-battle-2-unsigned.ipa
(cd ipa && zip -qry ../middle-earth-battle-2-unsigned.ipa Payload)
rm -rf ipa
echo "built apps/ios/build/middle-earth-battle-2-unsigned.ipa"
