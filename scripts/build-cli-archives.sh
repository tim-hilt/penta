#!/bin/sh
# Builds the standalone `penta` for each given Rust target into
# target/archives/penta-<target>.tar.gz (ADR-0043). Linux targets use
# cargo-zigbuild, so any host can build them; macOS targets build natively.
set -eu
cd "$(dirname "$0")/.."
out=target/archives
mkdir -p "$out"
for target in "$@"; do
    rustup target add "$target" >/dev/null
    case "$target" in
    *-apple-darwin) cargo build --release --locked -q -p penta-cli --target "$target" ;;
    *) cargo zigbuild --release --locked -q -p penta-cli --target "$target" ;;
    esac
    tar -czf "$out/penta-$target.tar.gz" -C "target/$target/release" penta
    echo "$out/penta-$target.tar.gz"
done
