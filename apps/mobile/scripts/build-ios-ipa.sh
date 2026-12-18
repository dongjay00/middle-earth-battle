#!/bin/sh
# Builds an UNSIGNED iOS release IPA:  sh scripts/build-ios-ipa.sh
# Output: apps/mobile/dist/middle-earth-battle-<version>-unsigned.ipa
#
# Without a paid Apple Developer account an iPhone will not run an app as downloaded. People install this IPA
# with a sideloading tool (AltStore, SideStore, Sideloadly) that re-signs it with their own free Apple ID
# (such installs expire after 7 days and must be refreshed). With a paid account use EAS Build + TestFlight instead.
#
# Needs CocoaPods ≥ 1.13. The macOS system Ruby (2.6) is too old for it, so this uses Homebrew's keg-only Ruby
# with CocoaPods in a private gem folder (one-time setup):
#   brew install ruby
#   GEM_HOME=~/.cache/middle-earth-battle/gems $(brew --prefix ruby)/bin/gem install cocoapods -v 1.16.2 --no-document
set -e
cd "$(dirname "$0")/.."
G="$HOME/.cache/middle-earth-battle/gems"
export GEM_HOME="$G" GEM_PATH="$G" PATH="$G/bin:$(brew --prefix ruby)/bin:$PATH" LANG=en_US.UTF-8
VERSION=$(node -p "require('./app.json').expo.version")

npx expo prebuild --platform ios
cd ios
xcodebuild -workspace app.xcworkspace -scheme app -configuration Release -sdk iphoneos -destination 'generic/platform=iOS' \
  -archivePath build/app.xcarchive archive CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY="" | tail -3
cd ..
rm -rf dist/Payload && mkdir -p dist/Payload
cp -R ios/build/app.xcarchive/Products/Applications/*.app dist/Payload/
(cd dist && rm -f "middle-earth-battle-$VERSION-unsigned.ipa" && zip -qry "middle-earth-battle-$VERSION-unsigned.ipa" Payload && rm -rf Payload)
echo "built dist/middle-earth-battle-$VERSION-unsigned.ipa"
