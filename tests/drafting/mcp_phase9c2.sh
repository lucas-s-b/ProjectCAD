#!/usr/bin/env bash
# End-to-end test of Phase 9 batch C2 through `cad-app --mcp --background` only (no OS input): a table with typed
# cells, a solid hatch with an island, Match layer, and DXF export of the table.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9c2.out
DXF=target/mcp_phase9c2.dxf
rm -f "$OUT" "$DXF"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true${4:+,$4}}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9c2","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a 2 x 2 table of 30 x 8 mm cells at (-90, 40), then two cells typed in Properties
  cw 2 Table
  st 3 "Table rows" "2"
  st 4 "Table columns" "2"
  at 5 -90 40
  call 6 key '{"key":"Escape"}'
  cw 7 Select
  at 8 -80 35
  st 9 "Cell 1 1" "Part"
  st 10 "Cell 2 2" "4"
  call 11 state '{}'
  # 2. a 70 x 50 rectangle with a circle inside, both selected, hatched solid: the circle is an island
  cw 20 Rect
  at 21 10 -20
  at 22 80 30
  cw 23 Circle
  at 24 45 5
  at 25 55 5
  cw 26 Select
  at 27 10 0
  at 28 55 5 '"shift":true'
  cw 29 "Hatch pattern"
  cw 30 Solid
  cw 31 Hatch
  call 32 state '{}'
  # 3. a new layer for the circle (index 4 is the hatch, 3 the circle); the rectangle takes the circle's layer
  cw 40 "+ Layer"
  cw 41 Select
  at 42 55 5
  cw 43 "To current layer"
  at 44 10 0
  cw 45 "Match layer"
  at 46 55 5
  call 47 state '{}'
  call 48 export_project "{\"path\":\"$DXF\"}"
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9c2.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
flat 11 | grep -qE '"Table":\{"cells":\["Part","","","4"\],"col_width":30(\.0)?,"cols":2,"pos":\[-90(\.0)?,40(\.0)?\],"row_height":8(\.0)?,"rows":2' || bad "table: $(flat 11 | grep -oE '"Table":\{[^}]*\}')"
flat 32 | grep -qF '"holes":[[[' || bad "hatch has no island: $(flat 32 | grep -oE '"Hatch":\{.{0,120}')"
flat 32 | grep -q '"pattern":"Solid"' || bad "hatch is not solid"
flat 47 | grep -q 'Moved1entitiestolayerLayer1' || bad "Match layer status: $(flat 47 | grep -oE '"status":"[^"]*"')"
flat 47 | grep -qE '"layer":1,"meta":\{\},"name":"Rect2"' || bad "rectangle not on layer 1"
grep -q '^Part$' "$DXF" || bad "DXF lacks the table's text"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9C2 PASS" || { echo "outputs in $OUT"; exit 1; }
