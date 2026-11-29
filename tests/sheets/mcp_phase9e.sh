#!/usr/bin/env bash
# End-to-end test of Phase 9 batch E through `cad-app --mcp --background` only (no OS input): a plate with a hole,
# a layout of the Standard views (Top, Iso, Front, Right) with dimensions and hidden lines, a front section, a title
# block, and PDF and SVG plots of the sheet.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9e.out
PDF=target/mcp_phase9e.pdf
SVG=target/mcp_phase9e.svg
SAVED=target/mcp_phase9e.cadproj
rm -f "$OUT" "$PDF" "$SVG" "$SAVED"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true${4:+,$4}}"; }
st() { call "$1" set_text "{\"name\":\"$2\",\"index\":${4:-0},\"text\":\"$3\"}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9e","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a 60 x 40 plate with a 20 mm hole, 20 mm thick
  cw 2 Rect
  at 3 0 0
  at 4 60 40
  cw 5 Circle
  at 6 30 20
  at 7 40 20
  cw 8 Select
  at 9 0 20
  at 10 40 20 '"shift":true'
  cw 11 Model
  st 12 Distance "20 mm"
  cw 13 Extrude
  call 14 state '{}'
  # 2. a layout with the standard views; the Front view (third viewport) cut by a section; a title block
  cw 20 "+ Layout"
  cw 21 "Standard views"
  call 22 click '{"x":600,"y":750}'
  cw 23 Section
  cw 24 "Title block"
  st 25 "Title block Drawn by" "Tester"
  call 26 state '{}'
  # 3. plots and save
  call 30 export_project "{\"path\":\"$PDF\"}"
  call 31 export_project "{\"path\":\"$SVG\"}"
  call 32 save_project "{\"path\":\"$SAVED\"}"
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9e.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
SAVEDFLAT=$(tr -d ' \n\r' < "$SAVED" 2>/dev/null)
flat 14 | grep -q '"feature_states":{"1":"Ok"}' || bad "plate not built: $(flat 14 | grep -oE '"feature_states":\{[^}]*\}')"
for dir in Top Iso Front Right; do
  echo "$SAVEDFLAT" | grep -q "\"dir\":\"$dir\"" || bad "no $dir view in the saved layout"
done
echo "$SAVEDFLAT" | grep -qE '"model":\{"dir":"Front","section":20(\.0)?,"hidden":true,"dims":true\}' || bad "front section: $(echo "$SAVEDFLAT" | grep -oE '"model":\{[^}]*"Front"[^}]*\}')"
echo "$SAVEDFLAT" | grep -qE '"title":\{"title":"[^"]*","drawn_by":"Tester"' || bad "title block not saved"
grep -qa '(Tester) Tj' "$PDF" || bad "PDF has no title block"
grep -qa '(60.00) Tj' "$PDF" || bad "PDF has no 60 mm dimension"
grep -qa ' re W n' "$PDF" || bad "PDF viewports are not clipped"
grep -q 'stroke-dasharray' "$SVG" && grep -q '<polygon' "$SVG" && grep -q '>Tester</text>' "$SVG" || bad "SVG lacks hidden lines, the cut or the title"
[ "$(grep -c '<clipPath' "$SVG")" -eq 4 ] || bad "SVG has $(grep -c '<clipPath' "$SVG") viewports, expected 4"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9E PASS" || { echo "outputs in $OUT"; exit 1; }
