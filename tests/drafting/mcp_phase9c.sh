#!/usr/bin/env bash
# End-to-end test of Phase 9 batch C through `cad-app --mcp --background` only (no OS input): Point, Donut, Break,
# multi-line text, To current layer, and DXF export of points and donuts.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9c.out
DXF=target/mcp_phase9c.dxf
rm -f "$OUT" "$DXF"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9c","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. two points, then a donut 10 / 30 mm at (60, 0)
  cw 2 Point
  at 3 -40 30
  at 4 -30 30
  cw 5 Donut
  st 6 "Donut inside" "10"
  st 7 "Donut outside" "30"
  at 8 60 0
  call 9 key '{"key":"Escape"}'
  call 10 state '{}'
  # 2. a line (0,0)-(40,0) broken between x = 10 and x = 30
  cw 20 Line
  at 21 0 0
  at 22 40 0
  call 23 key '{"key":"Escape"}'
  cw 24 Break
  at 25 10 0
  at 26 30 0
  call 27 state '{}'
  # 3. two-line text
  cw 30 Text
  st 31 "Text input" "first line\nsecond"
  at 32 0 -40
  call 33 key '{"key":"Escape"}'
  call 34 state '{}'
  # 4. a new layer becomes current; the donut, selected, moves to it
  cw 40 "+ Layer"
  cw 41 Select
  at 42 60 12
  cw 43 "To current layer"
  call 44 state '{}'
  call 45 export_project "{\"path\":\"$DXF\"}"
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9c.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
flat 10 | grep -qE '"Point":\{"pos":\[-40(\.0)?,30(\.0)?\]\}' || bad "first point missing: $(flat 10 | grep -oE '"Point":\{[^}]*\}' | head -2)"
[ "$(flat 10 | grep -oE '"Point":\{' | wc -l)" -eq 2 ] || bad "expected 2 points"
flat 10 | grep -qE '"Donut":\{"center":\[60(\.0)?,0(\.0)?\],"inner":5(\.0)?,"outer":15(\.0)?\}' || bad "donut: $(flat 10 | grep -oE '"Donut":\{[^}]*\}')"
flat 27 | grep -qE '"Line":\{"a":\[0(\.0)?,0(\.0)?\],"b":\[10(\.0)?,0(\.0)?\]\}' || bad "left piece after Break: $(flat 27 | grep -oE '"Line":\{[^}]*\}' | tr '\n' ' ')"
flat 27 | grep -qE '"Line":\{"a":\[30(\.0)?,0(\.0)?\],"b":\[40(\.0)?,0(\.0)?\]\}' || bad "right piece after Break"
grep '"id":34,' "$OUT" | grep -qF 'first line\\nsecond' || bad "two-line text: $(grep '"id":34,' "$OUT" | grep -oE 'text[^,]{0,60}' | tail -2)"
flat 44 | grep -q 'Moved1entitiestothecurrentlayer' || bad "To current layer status: $(flat 44 | grep -oE '"status":"[^"]*"')"
flat 44 | grep -qE '"layer":1,"meta":\{\},"name":"Donut' || bad "donut not on layer 1"
grep -q '^POINT' "$DXF" && grep -q '^42' "$DXF" || bad "DXF lacks POINT or the donut's bulges"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9C PASS" || { echo "outputs in $OUT"; exit 1; }
