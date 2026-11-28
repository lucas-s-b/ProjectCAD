#!/usr/bin/env bash
# End-to-end test of Phase 9 batch B through `cad-app --mcp --background` only (no OS input): the Model ribbon's
# primitives (wedge, cone, torus, prism) as part features, and a counterbored hole cut into the wedge from a sketch
# on its top face.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9b.out
rm -f "$OUT"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9b","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a wedge whose top is as long as its base: a 40 x 20 x 20 block from z 0 to 20
  cw 2 Model
  cw 3 "Add wedge"
  st 4 "Top length" "40 mm"
  call 5 state '{}'
  # 2. a sketch on the block's top (XY offset 20 mm), then the default hole: counterbore 11 x 6.4, 6.6 x 10, drill point
  st 10 "Sketch offset" "20 mm"
  cw 11 "Add sketch"
  cw 12 "Add hole"
  call 13 state '{}'
  # 3. the hole as a plain hole
  cw 14 "Hole type"
  cw 15 Plain
  call 16 state '{}'
  # 4. the other primitives, each a new body
  cw 20 "Add cone"
  cw 21 "Add torus"
  cw 22 "Add prism"
  call 23 state '{}'
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9b.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
vols() { flat "$1" | grep -oE '"bodies":\[[^]]*\]' | grep -oE '"volume":[0-9.e+-]+' | cut -d: -f2 | tr '\n' ' '; }
between() { awk -v v="$1" -v lo="$2" -v hi="$3" 'BEGIN {exit !(v != "" && v >= lo && v <= hi)}'; }
v5=$(vols 5); between "${v5%% *}" 15999 16001 || bad "block volume is '$v5', expected 16000"
flat 13 | grep -q '"sketch":1' || bad "the new sketch is not active"
# counterbore pi 5.5^2 6.41 + pi 3.3^2 3.6 + drill point pi 3.3^2 (3.3 / tan 59) / 3, facets within 1 %
v13=$(vols 13); between "${v13%% *}" 15200 15270 || bad "volume after the counterbored hole is '$v13', expected about 15245"
flat 13 | grep -qE '"feature_states":\{"1":"Ok","2":"Ok"\}' || bad "states after the hole: $(flat 13 | grep -oE '"feature_states":\{[^}]*\}')"
# plain: pi 3.3^2 10.01 + the drill point
v16=$(vols 16); between "${v16%% *}" 15600 15680 || bad "volume after the plain hole is '$v16', expected about 15635"
[ "$(vols 23 | wc -w)" -eq 4 ] || bad "expected 4 bodies after the cone, torus and prism, got: $(vols 23)"
flat 23 | grep -qE '"feature_states":\{"1":"Ok","2":"Ok","3":"Ok","4":"Ok","5":"Ok"\}' || bad "states: $(flat 23 | grep -oE '"feature_states":\{[^}]*\}')"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9B PASS" || { echo "outputs in $OUT"; exit 1; }
