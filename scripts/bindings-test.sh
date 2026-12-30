#!/usr/bin/env bash
# Usage: scripts/bindings-test.sh [test|bench]   (normally via `make bindings-test` / `make bindings-bench`)
# The Swift backend of the bindings generator (ADR-0049) outside the app. `test`
# round-trips the values of crates/bindings-test/interface between Rust and Swift
# under Address Sanitizer, and checks that nothing leaks. `bench` compares the
# generated bindings with those of `uniffi` for small values, long strings and
# large lists of records, and fails if ours are more than 10 % slower.
set -euo pipefail

cd "$(dirname "$0")/.."
mode=${1:-test}
crate=crates/bindings-test
out=target/bindings-test/$mode
rm -rf "$out"
mkdir -p "$out"

# Compiling for the Mac the tests run on.
export MACOSX_DEPLOYMENT_TARGET=27.0
flags=(-swift-version 5 -Xcc "-fmodule-map-file=$out/pentaBindingsFFI.modulemap")

case "$mode" in
  test)
    cargo build --locked -q -p penta-bindings-test
    lib=target/debug
    ;;
  bench)
    cargo build --release --locked -q -p penta-bindings-test
    cargo build --release --locked -q -p penta-bindings --features bindgen --bin uniffi-bindgen
    lib=target/release
    ;;
  *)
    echo "usage: $0 [test|bench]" >&2
    exit 2
    ;;
esac

cargo run --locked -q -p penta-bindgen -- "$crate/interface" "$out"

if [ "$mode" = test ]; then
  swiftc "${flags[@]}" -Onone -sanitize=address -o "$out/test" \
    "$crate/swift/test/main.swift" "$out/pentaBindings.swift" \
    -L "$lib" -lpenta_bindings_test
  # Rust's allocator is the system's, so the sanitizer sees its buffers too.
  # Leaks are counted by the test itself: LeakSanitizer is not there for arm64 macOS.
  "$out/test"
else
  target/release/uniffi-bindgen generate --language swift --metadata-no-deps \
    --out-dir "$out" "$lib/libpenta_bindings_test.a"
  swiftc "${flags[@]}" -Xcc "-fmodule-map-file=$out/pentaBenchFFI.modulemap" -O -o "$out/bench" \
    "$crate/swift/bench/main.swift" "$out/pentaBindings.swift" "$out/pentaBench.swift" \
    -L "$lib" -lpenta_bindings_test
  "$out/bench"
fi
