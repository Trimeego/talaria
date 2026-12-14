#!/bin/bash
# Builds build/talaria-voice (ADR 0023). Needs Xcode with the macOS 26 SDK; the helper runs on macOS 26 and later.
set -euo pipefail
cd "$(dirname "$0")"
export DEVELOPER_DIR=${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}
mkdir -p build
xcrun swiftc -O -swift-version 5 -target arm64-apple-macos26.0 main.swift Edge.swift -o build/talaria-voice
strip build/talaria-voice
