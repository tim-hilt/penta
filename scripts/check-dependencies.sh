#!/usr/bin/env bash
# Usage: scripts/check-dependencies.sh   (normally via `make lint`)
# ADR-0048: Cargo.lock may hold only the external crates in
# scripts/allowed-crates.txt. The list may only shrink: a crate that is not on
# it, and one on it that is gone, both fail. Dev and build dependencies are in
# the lock file too, so they count.
set -euo pipefail
cd "$(dirname "$0")/.."

allowed=scripts/allowed-crates.txt
# A package with a `source` is external; workspace crates have none.
found=$(awk '/^name = /{gsub(/"/, "", $3); name=$3} /^source = /{print name}' Cargo.lock | sort -u)
listed=$({ grep -v '^#' "$allowed" || true; } | sort -u)

status=0
for crate in $(comm -23 <(echo "$found") <(echo "$listed")); do
  echo "error: external crate '$crate' is in Cargo.lock but not in $allowed (ADR-0048)" >&2
  status=1
done
for crate in $(comm -13 <(echo "$found") <(echo "$listed")); do
  echo "error: '$crate' is gone from Cargo.lock: remove it from $allowed (ADR-0048)" >&2
  status=1
done
exit $status
