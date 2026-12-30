#!/usr/bin/env bash
# Usage: scripts/check-dependencies.sh [lockfile]   (normally via `make lint`)
# ADR-0048: Cargo.lock names only this workspace's crates. A package with a
# `source` is external, and dev and build dependencies are in the lock file too.
set -euo pipefail
cd "$(dirname "$0")/.."

lock=${1:-Cargo.lock}
found=$(awk '/^name = /{gsub(/"/, "", $3); name=$3} /^source = /{print name}' "$lock" | sort -u)
[ -z "$found" ] && exit 0
for crate in $found; do
  echo "error: external crate '$crate' is in $lock (ADR-0048)" >&2
done
exit 1
