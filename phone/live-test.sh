#!/bin/bash
# The real app with a real Hermes in a throwaway home, asked what a phone asks: TALARIA_TEST_HERMES_HOME=<tmp> ./live-test.sh
set -uo pipefail
cd "$(dirname "$0")"; R=$(cd .. && pwd); HH=${TALARIA_TEST_HERMES_HOME:?}; H=$(mktemp -d /tmp/tpl.XXXX); S="$H/Library/Application Support/Talaria"; mkdir -p "$S"
stop() { kill ${T:-} ${F:-} ${M:-} 2>/dev/null; wait ${T:-} 2>/dev/null; lsof -t "$S/terminals-v1.sock" 2>/dev/null | xargs kill 2>/dev/null; rm -rf "$H"; }
trap stop EXIT
cat > "$HH/config.yaml" <<C
model:
  provider: custom
  default: stub-model
  base_url: http://127.0.0.1:18766/v1
  api_key: stub
approvals:
  mode: manual
C
echo '{"enabled":true,"devices":[]}' > "$S/phone.json"
HERMES_HOME="$HH" hermes cron list | grep "Live check" >/dev/null || HERMES_HOME="$HH" hermes cron create "0 9 1 1 *" "Say hello" --name "Live check" >/dev/null
STUB_REQUEST_OUT="$H/request.json" python3 "$R/scripts/stub_llm.py" 18766 >/dev/null 2>&1 & M=$!
link/build/fakenet > "$H/url" 2>/dev/null & F=$!
sleep 2
env HOME="$H" HERMES_HOME="$HH" TALARIA_WINDOW=900x600 TALARIA_LINK="$PWD/link/build/talaria-link" TALARIA_LINK_CONTROL="$(cat "$H/url")" TALARIA_PHONE_CODE="$H/code" "$R/target/debug/talaria" >/dev/null 2>&1 & T=$!
for _ in $(seq 80); do [ -s "$H/code" ] && break; sleep .5; done
python3 live-test.py "$S/phone.sock" "$H/code" "$H/request.json"
