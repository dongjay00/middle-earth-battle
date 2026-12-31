#!/bin/sh
# Builds the web version into target/web (try it: python3 -m http.server 5320 -d target/web).
set -e
cd "$(dirname "$0")/../../.."
cargo build --release -p meb-shell --lib --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir target/web/pkg target/wasm32-unknown-unknown/release/meb_shell.wasm
cp crates/shell/web/index.html crates/shell/web/public/* target/web/
mkdir -p target/web/assets
for d in art ui tex fonts sfx; do rm -rf "target/web/assets/$d"; cp -R "apps/mobile/assets/$d" target/web/assets/; done
