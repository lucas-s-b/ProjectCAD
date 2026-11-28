#!/usr/bin/env bash
# End-to-end test of Phase 9 batch D blocks through `cad-app --mcp --background` only (no OS input): Create block from
# a rectangle and an attribute text, Insert block twice, an attribute value and a scale in Properties, rename, DXF
# BLOCK / INSERT / ATTRIB export, and Explode.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9d.out
DXF=target/mcp_phase9d.dxf
rm -f "$OUT" "$DXF"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true${4:+,$4}}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }
key() { call "$1" key "{\"key\":\"$2\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9d","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a 20 x 10 rectangle at (10, 10) and the attribute text {PART=Bolt} inside it; both selected, Create block
  cw 2 Rect
  at 3 10 10
  at 4 30 20
  cw 5 Text
  st 6 "Text input" "{PART=Bolt}"
  at 7 12 13
  key 8 Escape
  cw 9 Select
  at 10 10 15
  at 11 13 13.5 '"shift":true'
  cw 12 "Create block"
  call 13 state '{}'
  # 2. two inserts: at (50, 0) and (50, 30)
  cw 20 "Insert block"
  at 21 50 0
  at 22 50 30
  key 23 Escape
  call 24 state '{}'
  # 3. the second insert: attribute PART = Nut, scale 2; the block renamed Fastener
  cw 30 Select
  at 31 50 35
  st 32 "Attribute PART" "Nut"
  st 33 scale "2"
  st 34 "Block name" "Fastener"
  call 35 state '{}'
  call 36 export_project "{\"path\":\"$DXF\"}"
  # 4. Explode the first insert (at (50, 0)): a rectangle and a text
  at 40 50 5
  cw 41 Explode
  call 42 state '{}'
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9d.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
flat 13 | grep -q 'CreatedBlock1from2entities' || bad "create block: $(flat 13 | grep -oE '"status":"[^"]*"')"
flat 13 | grep -qE '"attrs":\[\{"default":"Bolt","height":[0-9.]+,"pos":\[2(\.0)?,3(\.0)?\],"tag":"PART"\}\]' || bad "attribute definition: $(flat 13 | grep -oE '"attrs":\[[^]]*\]' | head -1)"
flat 13 | grep -qE '"entities":1[^0-9]' || bad "the selection was not replaced by one insert"
[ "$(flat 24 | grep -oE '"Insert":\{' | wc -l)" -eq 3 ] || bad "expected 3 inserts after Insert block"
flat 35 | grep -qE '\["PART","Nut"\]' || bad "attribute value Nut not set"
flat 35 | grep -qE '"text":"Nut"' || bad "the insert does not show Nut"
flat 35 | grep -qE '"pos":\[50(\.0)?,30(\.0)?\],"scale":2(\.0)?' || bad "scale 2: $(flat 35 | grep -oE '"pos":\[50[^]]*\],"scale":[0-9.]+' | tr '\n' ' ')"
flat 35 | grep -q '"name":"Fastener"' || bad "rename"
grep -q '^BLOCKS$' "$DXF" && grep -q '^FASTENER_1$' "$DXF" && grep -q '^ATTDEF$' "$DXF" && grep -q '^ATTRIB$' "$DXF" || bad "DXF blocks section"
[ "$(grep -c '^INSERT$' "$DXF")" -eq 3 ] || bad "DXF has $(grep -c '^INSERT$' "$DXF") INSERTs, expected 3"
flat 42 | grep -q 'Exploded1entitiesinto2shapes' || bad "explode: $(flat 42 | grep -oE '"status":"[^"]*"')"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9D PASS" || { echo "outputs in $OUT"; exit 1; }
