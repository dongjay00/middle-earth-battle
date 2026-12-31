#!/bin/sh
# Makes every file of a release from the current commit, which GitHub must have built already, into target/dist.
# Nothing is published. Needs the keys in ~/.config/middle-earth-battle.
set -e
cd "$(dirname "$0")/.."
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
[ -z "$(git status --porcelain)" ] || { echo "commit first: the files must match a commit" >&2; exit 1; }
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf target/dist && mkdir -p target/dist
crates/shell/desktop/build.sh
crates/shell/desktop/collect.sh
cargo ndk -t arm64-v8a -P 29 -o apps/android/app/src/main/jniLibs build --release -p meb-shell --lib
(cd apps/android && ./gradlew assembleRelease -Prelease -q)
apps/ios/build-ipa.sh release
cp target/desktop/middle-earth-battle-* target/dist/
cp apps/android/app/build/outputs/apk/release/app-release.apk "target/dist/middle-earth-battle-$V.apk"
cp "apps/ios/build/middle-earth-battle-$V-unsigned.ipa" target/dist/
ls -l target/dist
