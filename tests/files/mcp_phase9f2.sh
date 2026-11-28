#!/usr/bin/env bash
# End-to-end test of Phase 9 batch F2 through `cad-app --mcp --background` only (no OS input): DWG export of a
# sketch and import of that DWG file.
cd "$(dirname "$0")/../.." || exit 1
OUT=target/mcp_phase9f2.out
DWG=target/mcp_phase9f2.dwg
rm -f "$OUT" "$DWG"

call() { printf '{"jsonrpc":"2.0","id":%s,"method":"tools/call","params":{"name":"%s","arguments":%s}}\n' "$1" "$2" "$3"; }
cw() { call "$1" click_widget "{\"name\":\"$2\",\"index\":${3:-0}}"; }
at() { call "$1" click "{\"x\":$2,\"y\":$3,\"world\":true}"; }

{
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"phase9f2","version":"0"}}}'
  printf '%s\n' '{"jsonrpc":"2.0","method":"notifications/initialized"}'
  # a line (0,0)-(40,0) and a circle of radius 10 at (20,20)
  cw 2 Line
  at 3 0 0
  at 4 40 0
  cw 5 Circle
  at 6 20 20
  at 7 30 20
  call 8 export_project "{\"path\":\"$DWG\"}"
  call 9 new_project '{}'
  call 10 import_project "{\"path\":\"$DWG\"}"
  call 11 state '{}'
} | target/debug/cad-app.exe --mcp --background > "$OUT" 2> target/mcp_phase9f2.err

fail=0
bad() { echo "FAIL: $1"; fail=1; }
flat() { grep "\"id\":$1," "$OUT" | sed 's/[\]n//g; s/[\]"/"/g; s/ //g'; }
[ "$(head -c 6 "$DWG")" = "AC1032" ] || bad "not a DWG 2018 file: $(head -c 6 "$DWG" | od -c | head -1)"
flat 10 | grep -q '"isError":false' || bad "import failed: $(grep '"id":10,' "$OUT" | cut -c1-200)"
flat 11 | grep -qE '"Line":\{"a":\[0(\.0)?,0(\.0)?\],"b":\[40(\.0)?,0(\.0)?\]\}' || bad "line did not come back"
flat 11 | grep -qE '"Circle":\{"center":\[20(\.0)?,20(\.0)?\],"radius":10(\.0)?\}' || bad "circle did not come back"
[ "$fail" -eq 0 ] && echo "MCP PHASE 9F2 PASS" || { echo "outputs in $OUT"; exit 1; }
