#!/bin/bash
# Installs the latest Talaria release for macOS:
#   curl -fsSL https://raw.githubusercontent.com/Trimeego/talaria/main/scripts/install.sh | bash
# It checks Apple's notarization before installing, needs no sudo, and changes nothing but the app.
# TALARIA_INSTALL_DIR chooses another folder; TALARIA_NO_OPEN=1 does not open it.
set -euo pipefail

main() {
  local repo="https://github.com/Trimeego/talaria"
  local dir="${TALARIA_INSTALL_DIR:-/Applications}"
  fail() { echo "Talaria was not installed: $*" >&2; exit 1; }

  [ "$(uname -s)" = Darwin ] || fail "it is a Mac app."
  [ "$(sw_vers -productVersion | cut -d. -f1)" -ge 13 ] || fail "it needs macOS 13 or later."
  [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] || fail "it needs a Mac with Apple silicon."
  if [ ! -w "$dir" ]; then
    [ -z "${TALARIA_INSTALL_DIR:-}" ] || fail "cannot write to $dir."
    dir="$HOME/Applications"
    mkdir -p "$dir"
  fi
  local app="$dir/Talaria.app"
  if [ -e "$app" ]; then
    echo "Talaria is already in $dir. It updates itself: Talaria menu, Check for Updates…"
    [ -n "${TALARIA_NO_OPEN:-}" ] || open "$app"
    return
  fi

  # The latest release's page ends in its tag, v<version>.
  local tag
  tag="$(curl -fsSLI --proto '=https' --proto-redir '=https' -o /dev/null -w '%{url_effective}' "$repo/releases/latest")"
  tag="${tag##*/}"
  [[ "$tag" =~ ^v[0-9]+(\.[0-9]+)+$ ]] || fail "no release was found."

  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  echo "Downloading Talaria ${tag#v}…"
  curl -fL --proto '=https' --proto-redir '=https' --progress-bar -o "$tmp/Talaria.zip" \
    "$repo/releases/download/$tag/Talaria-${tag#v}.zip"
  ditto -x -k "$tmp/Talaria.zip" "$tmp/app"

  local new="$tmp/app/Talaria.app"
  codesign --verify --deep --strict "$new" 2>/dev/null || fail "its signature is not valid."
  spctl --assess --type execute "$new" 2>/dev/null || fail "macOS does not accept it as notarized."
  [ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$new/Contents/Info.plist")" = dev.trimeego.talaria ] ||
    fail "the download is not Talaria."

  ditto "$new" "$app"
  echo "Installed $app"
  [ -n "${TALARIA_NO_OPEN:-}" ] || open "$app"
}

# In a function, so a download cut short runs nothing.
main "$@"
