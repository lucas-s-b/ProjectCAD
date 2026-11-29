#!/usr/bin/env bash
# End-to-end test of Phase 9 batch C3 through `cad-app --mcp --background` only (no OS input): a wide polyline, draw
# order, a gradient hatch, Layer previous after Isolate layers, and hot grips (Ctrl+click, Space to Rotate, click).
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9c3.out
DXF=target/mcp_phase9c3.dxf
rm -f "$OUT" "$DXF"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true${4:+,$4}}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }
key() { call "$1" key "{\"key\":\"$2\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9c3","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a polyline 2 mm wide (entity 1)
  cw 2 Polyline
  st 3 "Polyline width" "2"
  at 4 -60 20
  at 5 -20 20
  at 6 -20 50
  key 7 Enter
  key 8 Escape
  # 2. two rectangles (2, 3); the first is brought to front, then sent to back
  cw 10 Rect
  at 11 0 0
  at 12 30 20
  at 13 15 10
  at 14 45 30
  key 15 Escape
  at 16 0 5
  cw 17 "Bring to front"
  call 18 state '{}'
  cw 19 "Send to back"
  call 20 state '{}'
  # 3. a gradient hatch of rectangle 2
  cw 21 "Hatch pattern"
  cw 22 Gradient
  cw 23 Hatch
  call 24 state '{}'
  # 4. a second layer, Isolate layers with the hatch (layer 0) selected hides it, Layer previous shows it again
  cw 30 "+ Layer"
  cw 31 Select
  at 32 0 5
  cw 33 "Isolate layers"
  call 34 state '{}'
  cw 35 "Layer previous"
  call 36 state '{}'
  # 5. a line (0,-40)-(40,-40) (entity 5), selected after drawing: Ctrl+click its end grip, Space twice (Rotate), click
  #    straight above the grip: a quarter turn about (40,-40)
  cw 40 Line
  at 41 0 -40
  at 42 40 -40
  key 43 Escape
  at 44 40 -40 '"ctrl":true'
  key 45 Space
  key 46 Space
  at 47 40 -20
  call 48 state '{}'
  call 49 export_project "{\"path\":\"$DXF\"}"
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9c3.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
# entity $2 of state $1 as one line of JSON
ent() { flat "$1" | grep -oE "\"$2\":\{\"construction\":[a-z]+,\"group\":[a-z0-9]+,\"id\":$2,[^{]*\{[^}]*\}[^}]*\}[^}]*\}"; }
flat 18 | grep -oE '"name":"Polyline1".{0,200}' | grep -q '"width":2' || bad "polyline width"
ent 18 2 | grep -q '"order":1,' || bad "brought to front: $(ent 18 2)"
ent 20 2 | grep -q '"order":-1,' || bad "sent to back: $(ent 20 2)"
flat 24 | grep -q '"pattern":"Gradient"' || bad "no gradient hatch"
flat 34 | grep -q '"Isolated1layers"\|Isolated1layers' || bad "isolate: $(flat 34 | grep -oE '"status":"[^"]*"')"
flat 36 | grep -q 'Restoredthepreviouslayerstate' || bad "layer previous: $(flat 36 | grep -oE '"status":"[^"]*"')"
flat 36 | grep -qE '"name":"Layer1","visible":true' || bad "layer 1 is still hidden after Layer previous"
flat 48 | grep -qE '"Line":\{"a":\[40(\.0+[0-9]*)?,-80(\.0+[0-9]*)?\],"b":\[40(\.0)?,-40(\.0)?\]\}' || bad "grip rotate: $(flat 48 | grep -oE '"Line":\{[^}]*\}')"
grep -A8 '^POLYLINE' "$DXF" | grep -q '^40$' || bad "DXF wide polyline has no width"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9C3 PASS" || { echo "outputs in $OUT"; exit 1; }
