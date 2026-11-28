#!/usr/bin/env bash
# End-to-end test of Phase 9 batch D layouts through `cad-app --mcp --background` only (no OS input): a paper-space
# layout of a drawing, its viewport scale, a second viewport, Plot to PDF (export_project with the layout open), save
# and reload, and back to model space.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9d2.out
PDF=target/mcp_phase9d2.pdf
SAVED=target/mcp_phase9d2.cadproj
rm -f "$OUT" "$PDF" "$SAVED"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9d2","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a 2 m x 1 m rectangle, then a layout: A3 with one viewport fitted at 1:5
  cw 2 Rect
  at 3 0 0
  at 4 2000 1000
  call 5 key '{"key":"Escape"}'
  cw 6 "+ Layout"
  call 7 state '{}'
  # 2. the viewport at 1:10, a second viewport, A2 paper
  cw 10 "Viewport scale"
  cw 11 "1:10"
  cw 12 "Add viewport"
  cw 13 Paper
  cw 14 A2
  call 15 state '{}'
  # 3. plot, save, back to model space
  call 20 export_project "{\"path\":\"$PDF\"}"
  call 21 save_project "{\"path\":\"$SAVED\"}"
  cw 22 "Model space"
  call 23 state '{}'
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9d2.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
SAVEDFLAT=$(tr -d ' \n\r' < "$SAVED" 2>/dev/null)
flat 7 | grep -q '"status":""' || bad "+ Layout reported: $(flat 7 | grep -oE '"status":"[^"]*"')"
echo "$SAVEDFLAT" | grep -q '"layouts":{"1":{"id":1,"name":"Layout1","paper":\[594.0,420.0\]' || bad "saved layout: $(echo "$SAVEDFLAT" | grep -oE '"layouts":.{0,120}')"
echo "$SAVEDFLAT" | grep -qE '"scale":0\.1,"sketch":0' || bad "first viewport not at 1:10"
[ "$(echo "$SAVEDFLAT" | grep -oE '"scale":[0-9.]+,"sketch"' | wc -l)" -eq 2 ] || bad "expected 2 viewports"
head -c 8 "$PDF" | grep -q '%PDF-1.4' || bad "no PDF plot"
# A2 landscape in points: 594 x 420 mm at 72 / 25.4
grep -qa 'MediaBox \[0 0 1683.779528 1190.551181\]' "$PDF" || bad "plot page is not A2: $(grep -oa 'MediaBox \[[^]]*\]' "$PDF")"
grep -qa ' re W n' "$PDF" || bad "plot has no viewport clip"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9D2 PASS" || { echo "outputs in $OUT"; exit 1; }
