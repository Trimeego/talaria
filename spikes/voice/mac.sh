#!/bin/bash
# Phase 0 of ADR 0023 on this Mac: ./mac.sh <folder to build in> [live]   Builds and runs the silent probe, or
# the live test (live), as its own hardened, signed app (a bare binary would answer to the terminal's app for
# its permissions).
set -euo pipefail
cd "$(dirname "$0")"
out=${1:?a folder to build in}
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
app="$out/VoiceProbe.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS" "$out/src"
if [ "${2:-}" = live ]; then
  from=(-parse-as-library app/*.swift)
else
  cp mac-main.swift "$out/src/main.swift"
  from=(app/Probe.swift "$out/src/main.swift")
fi
xcrun swiftc -O -swift-version 5 -target arm64-apple-macos26.0 "${from[@]}" -o "$app/Contents/MacOS/VoiceProbe"
cat > "$app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>dev.trimeego.talaria.voiceprobe</string>
  <key>CFBundleName</key><string>Voice Probe</string>
  <key>CFBundleExecutable</key><string>VoiceProbe</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSUIElement</key>$([ "${2:-}" = live ] && echo '<false/>' || echo '<true/>')
  <key>LSMinimumSystemVersion</key><string>26.0</string>
  <key>NSMicrophoneUsageDescription</key><string>To test talking with your agents.</string>
  <key>NSSpeechRecognitionUsageDescription</key><string>To test talking with your agents.</string>
</dict></plist>
P
cat > "$out/voice.entitlements" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>com.apple.security.device.audio-input</key><true/></dict></plist>
P
# By hash, never by name: the name holds the developer's legal name.
id=$(security find-identity -v -p codesigning | awk '/"Developer ID Application:/{print $2; exit}')
codesign --force --options runtime --entitlements "$out/voice.entitlements" -s "${id:--}" "$app" 2>/dev/null
if [ "${2:-}" = live ]; then [ -n "${BUILD_ONLY:-}" ] || open -n "$app" --args "$out/live.txt"; exit; fi
rm -f "$out/probe.txt"
open -n "$app" --args "$out/probe.txt"
for _ in $(seq 900); do grep -qs '^done' "$out/probe.txt" && break; sleep 0.5; done
cat "$out/probe.txt"
