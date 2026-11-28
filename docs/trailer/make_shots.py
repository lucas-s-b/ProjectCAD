"""Screenshots for the trailer (docs/trailer/index.html), in Portuguese, through `cad-app --mcp --background` only.

Build first: cargo build -p cad-app -p cad-bench
Run from the repository root: python docs/trailer/make_shots.py
"""
import base64
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SHOTS = os.path.join(ROOT, "docs", "trailer", "shots")
TMP = os.path.join(ROOT, "target", "trailer")
EXE = ".exe" if os.name == "nt" else ""
APP = os.path.join(ROOT, "target", "debug", "cad-app" + EXE)
BENCH = os.path.join(ROOT, "target", "debug", "cad-bench" + EXE)

os.makedirs(SHOTS, exist_ok=True)
os.makedirs(TMP, exist_ok=True)
house, gears, beam = (os.path.join(TMP, n + ".cadproj") for n in ("house", "gears", "beam"))
subprocess.run([BENCH, "house", house], check=True)
subprocess.run([BENCH, "assembly", gears, "3", "100"], check=True)
subprocess.run([BENCH, "beam", beam], check=True)
settings = os.path.join(TMP, "settings.json")
with open(settings, "w", encoding="utf-8") as f:
    json.dump({"language": "Portuguese", "tutorial_done": True}, f)

calls = []  # (tool, arguments)
shots = {}  # request id -> file name


def call(tool, **args):
    calls.append((tool, args))


def cw(name, index=0):
    call("click_widget", name=name, index=index)


def at(x, y):
    call("click", x=x, y=y, world=True)


def shot(name):
    call("screenshot")
    shots[len(calls) + 1] = name  # ids start at 2: id 1 is initialize


# 1. 2D drafting: a plate with a hole, dimensions and a label; the bottom edge selected shows its constraints
cw("Rect"); at(0, 0); at(80, 50)
cw("Circle"); at(40, 25); at(52, 25)
cw("Dimension"); at(0, 0); at(80, 0); at(40, -12)
cw("Dimension"); at(80, 0); at(80, 50); at(94, 25)
cw("Text"); call("set_text", name="Text input", index=0, text="Placa de base"); at(0, 60)
call("key", key="Escape")
cw("Select")
call("key", key="F")
at(20, 0)
shot("01-desenho")

# 2. parametric part: profile, parameter t, extrude by t, cut the hole, then t = 10 mm
call("new_project")
cw("Rect"); at(0, 0); at(40, 20)
cw("Circle"); at(20, 10); at(24, 10)
call("key", key="Escape")
cw("Model")
cw("Param name"); call("type_text", text="t")
cw("Param expression"); call("type_text", text="5 mm")
cw("Add")
at(20, 0)
cw("Distance"); call("key", key="A", ctrl=True); call("type_text", text="t")
cw("Extrude")
at(24, 10)
cw("Operation"); cw("Cut"); cw("Extrude")
cw("Param t"); call("key", key="A", ctrl=True); call("type_text", text="10 mm"); call("key", key="Enter")
cw("3D")
call("key", key="F")
shot("02-parametrico")

# 3. mechanical parts and an exploded assembly with trail lines
call("new_project")
cw("Model")
cw("Gear"); cw("Add part")
cw("Bolt"); cw("Add part")
cw("Assembly")
cw("Component body"); cw("Body 1: Gear 1"); cw("Add component")
cw("Component body"); cw("Body 2: Bolt 2"); cw("Add component")
cw("3D")
call("key", key="F")
cw("Bolt 2 #1")
cw("Add explode step")
cw("Exploded view")
cw("Trail lines")
shot("03-pecas-explodidas")

# 4. a gear train assembly
call("open_project", path=gears)
cw("Assembly"); cw("3D"); call("key", key="F")
shot("04-montagem")

# 5. architecture: the house in 3D, then its plan
call("open_project", path=house)
cw("Model"); cw("3D"); call("key", key="F")
shot("05-arquitetura-3d")
cw("Ground"); cw("2D"); call("key", key="F")
shot("06-arquitetura-planta")

# 6. finite element study of a beam
call("open_project", path=beam)
cw("Model"); cw("Run static study"); call("state")
cw("3D"); call("key", key="F")
shot("07-analise")

# 7. light theme and command search
cw("View"); cw("Light theme")
call("key", key="K", ctrl=True); call("type_text", text="extr")
shot("09-busca-tema-claro")

lines = [json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
    "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "trailer", "version": "0"}}}),
    json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"})]
for i, (tool, args) in enumerate(calls, start=2):
    lines.append(json.dumps({"jsonrpc": "2.0", "id": i, "method": "tools/call", "params": {"name": tool, "arguments": args}}))
env = dict(os.environ, CAD_SETTINGS=settings)
out = subprocess.run([APP, "--mcp", "--background"], input="\n".join(lines) + "\n", capture_output=True, text=True,
                     encoding="utf-8", env=env).stdout

failed = 0
for line in out.splitlines():
    r = json.loads(line)
    i = r.get("id")
    if not isinstance(i, int) or i < 2:
        continue
    tool, args = calls[i - 2]
    res = r.get("result", {})
    if "error" in r or res.get("isError"):
        failed += 1
        print(f"FAIL {i} {tool} {args}: {json.dumps(r)[:200]}")
    elif i in shots:
        data = next(c["data"] for c in res["content"] if c.get("type") == "image")
        with open(os.path.join(SHOTS, shots[i] + ".png"), "wb") as f:
            f.write(base64.b64decode(data))
print(f"{len(shots)} shots in {SHOTS}, {failed} failed calls")
sys.exit(1 if failed else 0)
