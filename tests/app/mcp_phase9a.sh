#!/usr/bin/env bash
# End-to-end test of Phase 9 batch A through `cad-app --mcp --background` only (no OS input): the ribbon switches to
# the tab of a tool clicked by name, Explode, Measure, Overkill, Isolate / Restore layers, and the Explorer and Output.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9a.out
rm -f "$OUT"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9a","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # 1. a 30 x 20 rectangle (Rect is on the Sketch tab, Home is shown at start), selected after drawing
  cw 2 Rect
  at 3 0 0
  at 4 30 20
  # 2. Measure it (Modify tab), then Explode it into four lines
  cw 5 Measure
  call 6 state '{}'
  cw 7 Explode
  call 8 state '{}'
  # 3. two identical lines: Overkill removes one
  cw 10 Line
  at 11 0 40
  at 12 50 40
  call 13 key '{"key":"Escape"}'
  cw 14 Line
  at 15 0 40
  at 16 50 40
  call 17 key '{"key":"Escape"}'
  call 18 state '{}'
  cw 19 Overkill
  call 20 state '{}'
  # 4. Isolate layers with a selection, then Restore layers; the Explorer and Output are on screen
  cw 30 Select
  at 31 25 40
  cw 32 "Isolate layers"
  call 33 state '{}'
  cw 34 "Restore layers"
  call 35 widgets '{}'
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9a.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
flat 2 | grep -q '"tool":"Rect"' || bad "Rect not picked from another ribbon tab"
flat 6 | grep -q 'Measure(1):length100.00mm,area600.00mm' || bad "Measure of the 30 x 20 rectangle"
flat 8 | grep -q '"entities":4' || bad "Explode did not leave 4 entities"
flat 8 | grep -q '"Rect":{' && bad "the rectangle is still there after Explode"
flat 18 | grep -q '"entities":6' || bad "expected 6 entities before Overkill"
flat 20 | grep -q '"entities":5' || bad "Overkill did not remove the duplicate"
flat 20 | grep -q 'Overkill:removed1duplicates' || bad "Overkill status"
flat 33 | grep -q 'Isolated1layers' || bad "Isolate layers status"
flat 35 | grep -q '"name":"Explorersearch"' || bad "Explorer not drawn"
flat 35 | grep -q '"name":"Clearoutput"' || bad "Output not drawn"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9A PASS" || { echo "outputs in $OUT"; exit 1; }
