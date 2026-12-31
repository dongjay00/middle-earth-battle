#!/bin/sh
# What Vercel runs (see vercel.json): fetch the Rust tools, then build.
set -e
cd "$(dirname "$0")/../../.."
# our own copy: what the system has may be older, or set up for something else
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET CARGO_BUILD_RUSTFLAGS RUSTFLAGS RUSTC_WRAPPER RUSTUP_TOOLCHAIN
export RUSTUP_HOME="$PWD/target/tools/rustup" CARGO_HOME="$PWD/target/tools/cargo"
export PATH="$CARGO_HOME/bin:$PATH" RUSTUP_INIT_SKIP_PATH_CHECK=yes
mkdir -p target/tools
curl -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --profile minimal --default-toolchain stable --target wasm32-unknown-unknown
rustc --version
# the tool and the library must be the same version
V=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/version = "\(.*\)"/\1/p')
N="wasm-bindgen-$V-x86_64-unknown-linux-musl"
curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$V/$N.tar.gz" | tar xz -C target/tools
PATH="$PWD/target/tools/$N:$PATH" crates/shell/web/build.sh
