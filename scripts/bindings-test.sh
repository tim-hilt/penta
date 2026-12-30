#!/usr/bin/env bash
# Usage: scripts/bindings-test.sh    (normally via `make bindings-test`)
# The Swift backend of the bindings generator (ADR-0049) outside the app. `test`
# round-trips the values, objects and callbacks of crates/bindings-test/interface between Rust
# and Swift under Address Sanitizer, and again without the large values under
# Thread Sanitizer, and checks that nothing leaks.
set -euo pipefail

cd "$(dirname "$0")/.."
crate=crates/bindings-test
out=target/bindings-test
rm -rf "$out"
mkdir -p "$out"

# Compiling for the Mac the tests run on.
export MACOSX_DEPLOYMENT_TARGET=27.0
flags=(-swift-version 5 -Xcc "-fmodule-map-file=$out/pentaBindingsFFI.modulemap")

cargo build --locked -q -p penta-bindings-test
lib=target/debug

cargo run --locked -q -p penta-bindgen -- apple "$out" "$crate/interface" "$crate/interface-apple"

swiftc "${flags[@]}" -Onone -sanitize=address -o "$out/test" \
  "$crate/swift/test/main.swift" "$out/pentaBindings.swift" \
  -L "$lib" -lpenta_bindings_test
# Rust's allocator is the system's, so the sanitizer sees its buffers too.
# Leaks are counted by the test itself: LeakSanitizer is not there for arm64 macOS.
"$out/test"
swiftc "${flags[@]}" -Onone -sanitize=thread -o "$out/test-threads" \
  "$crate/swift/test/main.swift" "$out/pentaBindings.swift" \
  -L "$lib" -lpenta_bindings_test
# Rust's code is not instrumented, so it is only the Swift side that is watched.
"$out/test-threads" --quick
# What a callback isn't declared to throw can't be written: these must not compile, for the reason they name.
for snippet in "$crate"/swift/rejects/*.swift; do
  expected=$(sed -n '1s|^// expect: ||p' "$snippet")
  if swiftc "${flags[@]}" -swift-version 6 -parse-as-library -typecheck "$out/pentaBindings.swift" "$snippet" 2>"$out/rejected.txt"; then
    echo "$snippet compiles, but must not" >&2
    exit 1
  fi
  grep -qF "$expected" "$out/rejected.txt" || { echo "$snippet fails, but not with: $expected" >&2; cat "$out/rejected.txt" >&2; exit 1; }
done
