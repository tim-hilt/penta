#!/bin/sh
# Builds the spike for the simulator and launches it. Frames: xcrun simctl io 55BF3C58-3A69-4D16-83B6-473671DE5723 screenshot f.png
set -e; D=55BF3C58-3A69-4D16-83B6-473671DE5723; cd "$(dirname "$0")"
SDK=$(xcrun --sdk iphonesimulator --show-sdk-path)
rm -rf /tmp/Spike.app; mkdir /tmp/Spike.app
swiftc -parse-as-library -sdk "$SDK" -target arm64-apple-ios26.0-simulator -o /tmp/Spike.app/Spike main.swift
cp Info.plist /tmp/Spike.app/
xcrun simctl install "$D" /tmp/Spike.app
xcrun simctl terminate "$D" dev.spike.tabs 2>/dev/null || true
SIMCTL_CHILD_AUTODRIVE=${1:-hold} xcrun simctl launch --console-pty "$D" dev.spike.tabs
