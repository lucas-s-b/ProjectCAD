#!/usr/bin/env bash
# End-to-end test of Phase 9 batch F through `cad-app --mcp --background` only (no OS input): the Spreadsheet tab,
# a formula, aliases that become parameters, an extrude driven by the sheet, and CSV export of the sheet.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9f.out
CSV=target/mcp_phase9f.csv
rm -f "$OUT" "$CSV"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9f","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. sheet: A1 "Depth", B1 60 mm aliased depth_full, B2 = B1 / 2 aliased depth
  cw 2 Spreadsheet
  cw 3 "Cell A1"
  st 4 "Cell content" "Depth"
  cw 5 "Cell B1"
  st 6 "Cell content" "60 mm"
  st 7 "Cell alias" "depth_full"
  cw 8 "Cell B2"
  st 9 "Cell content" "=B1 / 2"
  st 10 "Cell alias" "depth"
  call 11 state '{}'
  # 2. a 10 x 10 square extruded by the parameter depth (30 mm)
  cw 20 "Model space"
  cw 21 2D
  cw 22 Rect
  at 23 0 0
  at 24 10 10
  cw 25 Model
  at 26 5 0
  st 27 Distance "depth"
  cw 28 Extrude
  call 29 state '{}'
  # 3. B1 = 80 mm: depth becomes 40 mm and the extrude follows; CSV of the sheet
  cw 30 Spreadsheet
  cw 31 "Cell B1"
  st 32 "Cell content" "80 mm"
  call 33 state '{}'
  call 34 export_project "{\"path\":\"$CSV\"}"
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9f.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
vol() { flat "$1" | grep -oE '"bodies":\[\{[^]]*' | grep -oE '"volume":[0-9.e+-]+' | head -1 | cut -d: -f2; }
near() { awk -v a="$1" -v b="$2" 'BEGIN {d = a - b; if (d < 0) d = -d; exit !(a != "" && d <= 1e-6 * b)}'; }
flat 11 | grep -qE '"param_values":\{[^}]*"depth":30(\.0)?[,}]' || bad "depth parameter: $(flat 11 | grep -oE '"param_values":\{[^}]*\}')"
flat 11 | grep -qE '"depth_full":60(\.0)?[,}]' || bad "depth_full parameter"
near "$(vol 29)" 3000 || bad "volume with depth 30 mm is '$(vol 29)', expected 3000"
near "$(vol 33)" 4000 || bad "volume after B1 = 80 mm is '$(vol 33)', expected 4000"
head -1 "$CSV" | grep -q 'Depth,80.00 mm$' || bad "CSV row 1: $(head -1 "$CSV")"
grep -q '^,40.00 mm$' "$CSV" || bad "CSV row 2: $(sed -n 2p "$CSV")"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9F PASS" || { echo "outputs in $OUT"; exit 1; }
