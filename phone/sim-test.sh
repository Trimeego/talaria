#!/bin/bash
# The phone app against a throwaway Talaria with made-up data, over a fake Tailscale network: no account,
# no Hermes, nothing of the user's. ./sim-test.sh <folder for pictures> <screen>…  (Store.show names them; "start" is
# how the app really opens). HOOK=<command> runs at each screen, with the Mac app's process id in $MAC.
# DEV="iPad Air 11-inch (M4)", LIGHT=1, DEMO=<TALARIA_DEMO mode> change what is shown.
set -uo pipefail
cd "$(dirname "$0")"; R=$(cd .. && pwd); OUT=${1:?}; shift; H=$(mktemp -d /tmp/tph.XXXX); APP=dev.trimeego.talaria.phone
export DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer
DEV=${DEV:-iPhone 18 Pro}; S="$H/Library/Application Support/Talaria"; mkdir -p "$S" "$H/w"
stop() {
  kill ${T:-} ${F:-} 2>/dev/null; wait ${T:-} 2>/dev/null
  lsof -t "$S/terminals-v1.sock" 2>/dev/null | xargs kill 2>/dev/null # only this run's host
  xcrun simctl terminate "$DEV" $APP 2>/dev/null; [ -n "${KEEP:-}" ] || xcrun simctl shutdown "$DEV" 2>/dev/null; rm -rf "$H"; }
trap stop EXIT
echo '{"enabled":true,"devices":[]}' > "$S/phone.json"
[ -x link/build/fakenet ] || link/build.sh fakenet; [ -x link/build/talaria-link ] || link/build.sh helper
link/build/fakenet > "$H/url" 2>/dev/null & F=$!
HOME=$H ZDOTDIR=$H "$R/target/debug/examples/open_terminal" "$R/target/debug/talaria" "${CWD:-/tmp/kraft}" "${RUN:-top -o cpu -s 2 -n 20 -stats pid,cpu,mem,time}" >/dev/null
sleep 1
env HOME="$H" ${DEMO_HOME:+HERMES_HOME="$DEMO_HOME"} ${LIVE:+TALARIA_WINDOW=1000x700} TALARIA_DEMO_PHONE=1 TALARIA_SHOW_TERMINAL=1 TALARIA_LINK="$PWD/link/build/talaria-link" TALARIA_LINK_CONTROL="$(cat "$H/url")" \
  TALARIA_PHONE_CODE="$H/code" TALARIA_DEMO="${DEMO:-projects}" "$R/target/debug/talaria" > "$OUT/talaria.log" 2>&1 & T=$!
for _ in $(seq 60); do [ -s "$H/code" ] && break; sleep .5; done
[ -s "$H/code" ] || { echo "no pairing code"; exit 1; }
xcrun simctl bootstatus "$DEV" -b >/dev/null; xcrun simctl ui "$DEV" appearance "$([ -n "${LIGHT:-}" ] && echo light || echo dark)"
xcrun simctl uninstall "$DEV" $APP 2>/dev/null
xcrun simctl install "$DEV" ios/build/Build/Products/Debug-iphonesimulator/Talaria.app
export SIMCTL_CHILD_TALARIA_CONTROL; SIMCTL_CHILD_TALARIA_CONTROL=$(cat "$H/url")
code=$(cat "$H/code")
for s in "$@"; do
  [ "$s" = start ] && unset SIMCTL_CHILD_TALARIA_SHOW || export SIMCTL_CHILD_TALARIA_SHOW=$s
  SIMCTL_CHILD_TALARIA_UNLOCKED=1 SIMCTL_CHILD_TALARIA_CODE=$code xcrun simctl launch "$DEV" $APP >/dev/null; code=
  sleep "${WAIT:-12}"; xcrun simctl io "$DEV" screenshot "$OUT/$s.png" 2>/dev/null; echo "$s"
  [ -z "${HOOK:-}" ] || MAC=$T bash -c "$HOOK"
  xcrun simctl terminate "$DEV" $APP
done
