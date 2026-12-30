#!/usr/bin/env bash
# Builds crates/web for the browser into web/generated: cargo for
# wasm32-unknown-unknown with the `web` profile, and the module of penta-bindgen
# (penta.js and penta.d.ts, ADR-0049) that the app imports and that loads the wasm by itself.
set -euo pipefail
cd "$(dirname "$0")/.."

rustup target add wasm32-unknown-unknown >/dev/null
# Nothing here needs the names and producers that `wasm-bindgen` (which the profile keeps them for) read.
export CARGO_PROFILE_WEB_STRIP=true

# The cloud crate without its native code must keep building for the web (ADR-0016).
cargo build --locked -q --profile web --target wasm32-unknown-unknown \
    -p penta-cloud --no-default-features
cargo build --locked -q --profile web --target wasm32-unknown-unknown -p penta-web
rm -rf web/generated
mkdir -p web/generated
cp target/wasm32-unknown-unknown/web/penta_web.wasm web/generated/penta_web_bg.wasm
cargo run --locked -q -p penta-bindgen -- web-standalone web/generated crates/web/interface
cp apple/penta/Resources/sample.excalidraw web/generated/
# The font is served as is: the web app reads the TTF itself (no woff2).
cp apple/penta/Resources/Fonts/Excalifont-Regular.ttf web/generated/
