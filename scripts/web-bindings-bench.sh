#!/usr/bin/env bash
# Usage: scripts/web-bindings-bench.sh   (normally via `make web-bindings-bench`)
# Compares the web backend of the bindings generator (ADR-0049) with `wasm-bindgen` for
# small values, long strings and large lists of records, in Node, and fails if ours
# is more than 10 % slower. Both bind the same functions of crates/bindings-test in
# one wasm module, built for size as the app is. Goes with `wasm-bindgen` (ticket 39).
set -euo pipefail
cd "$(dirname "$0")/.."

# The CLI must be the version of the `wasm-bindgen` crate in Cargo.lock.
version=$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/[^0-9.]/, ""); print; exit}' Cargo.lock)
if [ "$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')" != "$version" ]; then
    cargo install --locked wasm-bindgen-cli --version "$version"
fi
rustup target add wasm32-unknown-unknown >/dev/null

out=target/web-bindings-bench
rm -rf "$out"
mkdir -p "$out"
cargo rustc --locked -q --profile web --target wasm32-unknown-unknown \
    -p penta-bindings-test --lib --crate-type cdylib --features bench
wasm-bindgen --target web --remove-name-section --remove-producers-section --out-dir "$out" \
    --out-name penta_web target/wasm32-unknown-unknown/web/penta_bindings_test.wasm
cargo run --locked -q -p penta-bindgen -- web "$out" \
    crates/bindings-test/interface crates/bindings-test/interface-bench
node web/scripts/bindings-bench.mjs "$out"
