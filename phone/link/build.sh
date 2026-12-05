#!/bin/bash
# ./build.sh helper | sim | ios | fakenet   (needs Go; the Go version in go.mod is fetched if missing)
set -euo pipefail
cd "$(dirname "$0")"
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer GOTOOLCHAIN=auto CGO_ENABLED=1
mkdir -p build
lib() { # sdk, clang's version flag
  local sdk=$1 sdkroot cc; sdkroot=$(xcrun --sdk "$sdk" --show-sdk-path); cc=$(xcrun --sdk "$sdk" --find clang)
  mkdir -p "build/$sdk"
  GOOS=ios GOARCH=arm64 CC="$cc" CGO_CFLAGS="-arch arm64 -isysroot $sdkroot $2" CGO_LDFLAGS="-arch arm64 -isysroot $sdkroot $2" \
    go build -trimpath -ldflags='-s -w' -tags ios -buildmode=c-archive -o "build/$sdk/liblink.a" ./lib
}
case "${1:-}" in
  helper) CGO_LDFLAGS=-mmacosx-version-min=13.0 CGO_CFLAGS=-mmacosx-version-min=13.0 go build -trimpath -ldflags='-s -w' -o build/talaria-link ./helper ;;
  fakenet) go build -o build/fakenet ./fakenet ;;
  sim) lib iphonesimulator -mios-simulator-version-min=26.0 ;;
  ios) lib iphoneos -miphoneos-version-min=26.0 ;;
  *) sed -n 2p "$0"; exit 2 ;;
esac
