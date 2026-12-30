#!/usr/bin/env bash
# Usage: scripts/build-core-apple.sh   (normally via `make core-apple`)
# Builds the Rust bindings crate for iOS device, iOS simulator and macOS
# (arm64) and packages the static libraries into
#   apple/Generated/pentaCoreFFI.xcframework
# next to the generated Swift bindings
#   apple/Generated/pentaCore.swift     (uniffi)
#   apple/Generated/pentaBindings.swift (penta-bindgen, ADR-0049)
# All are build artefacts (git-ignored) that the Xcode project links/compiles.
set -euo pipefail

cd "$(dirname "$0")/.."
out=apple/Generated
lib=libpenta_bindings.a
targets=(aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim)

# Keep in sync with deploymentTarget in apple/project.yml.
export IPHONEOS_DEPLOYMENT_TARGET=26.0
export MACOSX_DEPLOYMENT_TARGET=27.0

installed=$(rustup target list --installed)
for t in "${targets[@]}"; do
  grep -qx "$t" <<<"$installed" || rustup target add "$t"
done

for t in "${targets[@]}"; do
  cargo build --release --locked -p penta-bindings --target "$t"
done

# The generator runs on the host and reads the interface metadata embedded in
# the library, so the Swift code always matches the compiled Rust.
cargo build --release --locked -p penta-bindings --features bindgen --bin uniffi-bindgen
rm -rf "$out"
mkdir -p "$out/headers"
target/release/uniffi-bindgen generate --language swift --metadata-no-deps \
  --out-dir "$out" "target/aarch64-apple-darwin/release/$lib"

# UniFFI makes everything public, and Swift keeps public code alive even where
# nothing calls it, and with it all of the core. Internal, what a target
# doesn't use is stripped: the Share extension is a seventh of the size.
sed -E -e 's/^( *)(public|open) /\1/' -e 's/^( *)(required|convenience|static) public /\1\2 /' \
  "$out/pentaCore.swift" >"$out/pentaCore.internal.swift"
mv "$out/pentaCore.internal.swift" "$out/pentaCore.swift"

# Our own generator: the C header with its module map and the Swift of
# crates/bindings/interface. The Rust glue is made by the crate's build.
cargo run --locked --quiet -p penta-bindgen -- crates/bindings/interface "$out"

# xcodebuild expects one module map, called module.modulemap, for both modules.
mv "$out"/*FFI.h "$out/headers/"
cat "$out"/*FFI.modulemap >"$out/headers/module.modulemap"
rm "$out"/*FFI.modulemap

args=()
for t in "${targets[@]}"; do
  args+=(-library "target/$t/release/$lib" -headers "$out/headers")
done
xcodebuild -create-xcframework "${args[@]}" -output "$out/pentaCoreFFI.xcframework" >/dev/null
rm -rf "$out/headers"
