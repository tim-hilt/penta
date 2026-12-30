#!/usr/bin/env bash
# Usage: scripts/boot-sim.sh <simulator name or UDID>
# Boots the simulator and waits for it. Others are shut down first, as each takes
# gigabytes of RAM, unless an xcodebuild is running that may be testing on one.
# The software keyboard is kept up: a simulator that has seen a hardware keyboard
# minimizes it, and UI tests tap its keys.
set -euo pipefail

uuid='[0-9A-F]{8}(-[0-9A-F]{4}){3}-[0-9A-F]{12}'
# Of same-named simulators, the last listed has the newest runtime.
id=$(xcrun simctl list devices available | grep -F -e "    $1 (" -e "($1)" | grep -oE "$uuid" | tail -1) ||
    { echo "error: no simulator '$1'" >&2; exit 1; }
if ! pgrep -xq xcodebuild; then
    for other in $(xcrun simctl list devices booted | grep -oE "$uuid" | grep -vx "$id"); do
        xcrun simctl shutdown "$other"
    done
fi
xcrun simctl bootstatus "$id" -b >/dev/null
xcrun simctl spawn "$id" defaults write com.apple.keyboard.preferences AutomaticMinimizationEnabled -bool false
# The root of the sender tests' server, so that the simulator trusts it as a Device would.
xcrun simctl keychain "$id" add-root-cert "$(dirname "$0")/../apple/pentaTests/Fixtures/tls/root.cer"
