#!/bin/bash
# The iPhone app: ./build.sh sim | ios [xcodebuild settings…]   (Xcode, Zig, Go, the Rust iOS targets)
set -euo pipefail
cd "$(dirname "$0")"
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
case "${1:-}" in
  sim) target=aarch64-apple-ios-sim sdk=iphonesimulator config=Debug ;;
  ios) target=aarch64-apple-ios sdk=iphoneos config=Release ;;
  *) sed -n 2p "$0"; exit 2 ;;
esac
link/build.sh "$1"
cp ../crates/talaria-ui/assets/web/guard.js ios/Talaria/guard.js
(cd core && cargo build --quiet --release --target "$target")
shift
xcodebuild -quiet -project ios/Talaria.xcodeproj -scheme Talaria -configuration "${CONFIG:-$config}" -sdk "$sdk" -derivedDataPath ios/build "$@" build
