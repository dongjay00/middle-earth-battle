#!/bin/sh
# What Vercel runs (see vercel.json): fetch the Rust tools, then build.
set -e
cd "$(dirname "$0")/../../.."
export PATH="$HOME/.cargo/bin:$PATH"
command -v rustup >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
rustup target add wasm32-unknown-unknown
# the tool and the library must be the same version
V=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')
N="wasm-bindgen-$V-x86_64-unknown-linux-musl"
mkdir -p target/tools
curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$V/$N.tar.gz" | tar xz -C target/tools
PATH="$PWD/target/tools/$N:$PATH" crates/shell/web/build.sh
