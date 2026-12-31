#!/bin/sh
# Builds the Rust side for the platform Xcode is building. Run by the "Rust" build phase.
set -e
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
cd "$(dirname "$0")/../.."
case "$PLATFORM_NAME" in
  iphonesimulator) target=aarch64-apple-ios-sim profile=fast ;; # skips the slow link step
  *) target=aarch64-apple-ios profile=release ;;
esac
# Xcode's variables would make cargo build its host tools for the phone
unset SDKROOT
exec env IPHONEOS_DEPLOYMENT_TARGET="$IPHONEOS_DEPLOYMENT_TARGET" \
  cargo rustc --profile "$profile" -p meb-shell --lib --target "$target" --crate-type staticlib
