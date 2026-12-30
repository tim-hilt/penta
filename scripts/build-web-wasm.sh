#!/usr/bin/env bash
# Builds crates/web for the browser into web/generated: cargo for
# wasm32-unknown-unknown with the `web` profile, then `wasm-bindgen --target web`,
# and the module of penta-bindgen (penta.js and penta.d.ts, ADR-0049) that the app
# imports: it loads the wasm and re-exports what wasm-bindgen makes. The exports
# of penta-bindgen's glue stay in the wasm that wasm-bindgen writes.
# The CLI must be the version of the `wasm-bindgen` crate in Cargo.lock; it is
# installed (once per version) if missing.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/[^0-9.]/, ""); print; exit}' Cargo.lock)
if [ "$(wasm-bindgen --version 2>/dev/null | awk '{print $2}')" != "$version" ]; then
    cargo install --locked wasm-bindgen-cli --version "$version"
fi
rustup target add wasm32-unknown-unknown >/dev/null

# The cloud crate without its native code must keep building for the web (ADR-0016).
cargo build --locked -q --profile web --target wasm32-unknown-unknown \
    -p penta-cloud --no-default-features
cargo build --locked -q --profile web --target wasm32-unknown-unknown -p penta-web
rm -rf web/generated
mkdir -p web/generated
wasm-bindgen --target web --remove-name-section --remove-producers-section --out-dir web/generated \
    target/wasm32-unknown-unknown/web/penta_web.wasm
cargo run --locked -q -p penta-bindgen -- web web/generated crates/web/interface
# Only the JS needs the wasm's types; the bundler treats the .wasm as an asset.
rm web/generated/penta_web_bg.wasm.d.ts
cp apple/penta/Resources/sample.excalidraw web/generated/
# The font is served as is: the web app reads the TTF itself (no woff2).
cp apple/penta/Resources/Fonts/Excalifont-Regular.ttf web/generated/
