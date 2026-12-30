#!/usr/bin/env bash
# Builds the web backend of the bindings generator (ADR-0049) outside the app, for the
# Vitest tests in web/src/bindings: crates/bindings-test as wasm, loaded by its own
# JavaScript (`web-standalone`, no `wasm-bindgen`), into target/web-bindings-test.
# It is never part of what ships.
set -euo pipefail
cd "$(dirname "$0")/.."

out=target/web-bindings-test
rustup target add wasm32-unknown-unknown >/dev/null
# `cargo rustc` makes the wasm module: the crate's types are `staticlib` and `lib`, for Swift.
cargo rustc --locked -q --profile web --target wasm32-unknown-unknown \
    -p penta-bindings-test --lib --crate-type cdylib
rm -rf "$out"
mkdir -p "$out"
cp target/wasm32-unknown-unknown/web/penta_bindings_test.wasm "$out/"
cargo run --locked -q -p penta-bindgen -- web-standalone "$out" crates/bindings-test/interface crates/bindings-test/interface-web
