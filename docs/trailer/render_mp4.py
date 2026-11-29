"""Renders the trailer (the same scenes as index.html) to an MP4, frame by frame with Pillow, encoded by ffmpeg.

Needs: pip install pillow numpy imageio-ffmpeg. Fonts: Segoe UI (Windows).
Run from the repository root: python docs/trailer/render_mp4.py [out.mp4]
"""
import math
import os
import subprocess
import sys

import imageio_ffmpeg
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "ProjectCAD-trailer-pt.mp4")
W, H, FPS = 1920, 1080, 30
S = W / 1280  # the page is laid out on a 1280x720 stage
FADE = 0.6

BG = (11, 17, 24)
INK = (242, 245, 248)
SOFT = (159, 176, 194)
BLUE = (47, 134, 214)
ORANGE = (242, 157, 42)
FONTS = "C:/Windows/Fonts/"


def font(name, px):
    return ImageFont.truetype(FONTS + name, round(px * S))


F_K = font("seguisb.ttf", 18)
F_H2 = font("segoeuib.ttf", 50)
F_CHIP = font("segoeui.ttf", 16)
F_P = font("segoeui.ttf", 19)
F_DIM = font("segoeui.ttf", 14)
F_LOGO = font("seguibl.ttf", 104)
F_SUB = font("segoeui.ttf", 26)
F_FMT_B = font("seguisb.ttf", 22)
F_FMT = font("segoeuib.ttf", 22)
F_URL = font("seguisb.ttf", 22)

SCENES = [
    dict(kind="intro", t=5),
    dict(kind="shot", t=7, side="l", k="Desenho 2D", h="Desenhe com precisão de milímetro",
         chips=["Linhas, arcos e splines", "Cotas e textos", "Camadas", "Snap e coordenadas", "Aparar, estender, deslocar", "Restrições geométricas"],
         shots=["01-desenho"], focus=(.35, .5), dim="Importa e exporta DXF e SVG, exporta PDF"),
    dict(kind="shot", t=7, side="r", k="Modelagem 3D paramétrica", h="Mude um número, o modelo se refaz",
         chips=["Extrusão e revolução", "Varredura e loft", "Arredondamentos e chanfros", "Casca e inclinação", "Padrões e espelho", "Parâmetros com unidades"],
         shots=["02-parametrico"], focus=(.3, .45), dim="espessura t = 10 mm, furo passante por corte"),
    dict(kind="shot", t=8, side="l", k="Peças mecânicas e montagens", h="Engrenagens, parafusos e juntas que se movem",
         chips=["Engrenagens, eixos, molas", "Parafusos com rosca", "Rolamentos", "Juntas e estudo de movimento", "Vista explodida", "Lista de materiais", "Interferência"],
         shots=["03-pecas-explodidas", "04-montagem"], focus=(.4, .4), dim="montagens grandes com desenho instanciado"),
    dict(kind="shot", t=8, side="r", k="Arquitetura", h="Da planta à casa em 3D",
         chips=["Paredes com junções automáticas", "Portas e janelas", "Escadas e telhados", "Cômodos com área", "Vários pavimentos"],
         shots=["06-arquitetura-planta", "05-arquitetura-3d"], focus=(.3, .5), dim="exporta IFC4"),
    dict(kind="shot", t=7, side="l", k="Análise de engenharia", h="Saiba se a peça aguenta antes de fabricar",
         chips=["Propriedades de massa", "Elementos finitos", "Tensão de von Mises", "Fator de segurança", "Resultados validados"],
         shots=["07-analise"], focus=(.4, .45), dim="cada resultado marcado como exato, aproximado ou validado"),
    dict(kind="shot", t=7, side="r", k="Interface", h="Organizada do seu jeito",
         chips=["Busca de comandos (Ctrl+K)", "Tema claro e escuro", "Seções recolhíveis", "Painéis encaixáveis", "Atalhos configuráveis", "14 idiomas"],
         shots=["09-busca-tema-claro"], focus=(.45, .25), dim="tutorial guiado na primeira abertura"),
    dict(kind="formats", t=7),
    dict(kind="outro", t=7),
]
IMAGES = {n: Image.open(os.path.join(HERE, "shots", n + ".png")).convert("RGB") for s in SCENES for n in s.get("shots", [])}


def ease(x):  # close to cubic-bezier(.2,.7,.2,1)
    x = min(max(x, 0.0), 1.0)
    return 1 - (1 - x) ** 3


def anim(t, delay, dur):
    return ease((t - delay) / dur)


def background():
    im = Image.new("RGB", (W, H), BG)
    d = ImageDraw.Draw(im, "RGBA")
    step = round(40 * S)
    for x in range(0, W, step):
        d.line([(x, 0), (x, H)], fill=(120, 160, 200, 33))
    for y in range(0, H, step):
        d.line([(0, y), (W, y)], fill=(120, 160, 200, 33))
    return im


BASE = background()


def text_layer(draw_fn, size):
    layer = Image.new("RGBA", size, (0, 0, 0, 0))
    draw_fn(ImageDraw.Draw(layer))
    return layer


def paste_fade(frame, layer, x, y, a):
    if a <= 0:
        return
    if a < 1:
        layer = layer.copy()
        layer.putalpha(layer.getchannel("A").point(lambda v: round(v * a)))
    frame.alpha_composite(layer, (round(x), round(y)))


def wrap(text, f, width):
    lines, cur = [], ""
    for word in text.split():
        trial = (cur + " " + word).strip()
        if f.getlength(trial) <= width or not cur:
            cur = trial
        else:
            lines.append(cur)
            cur = word
    return lines + [cur]


def rise(frame, layer, x, y, t, delay, dur=0.7):
    p = anim(t, delay, dur)
    paste_fade(frame, layer, x, y + (1 - p) * 18 * S, p)


def label(text, f, color):
    # sized by the font's ascent and descent, not the glyphs, so stacked lines keep one rhythm
    ascent, descent = f.getmetrics()
    return text_layer(lambda d: d.text((0, 0), text, font=f, fill=color), (math.ceil(f.getlength(text)) + 2, ascent + descent))


def chip(text, f, border, fill):
    pad_x, pad_y = 12 * S, 6 * S
    box = f.getbbox(text)
    w, h = box[2] + 2 * pad_x, (box[3] - box[1]) + 2 * pad_y + 2
    def draw(d):
        d.rounded_rectangle([0, 0, w - 1, h - 1], radius=6 * S, fill=fill, outline=border, width=max(1, round(S)))
        d.text((pad_x, pad_y - box[1]), text, font=f, fill=INK)
    return text_layer(draw, (math.ceil(w), math.ceil(h)))


def chips_flow(frame, texts, x, y, width, t, first_delay, f=F_CHIP, colors=None):
    gap = 8 * S
    cx, cy, row_h = x, y, 0
    for i, s in enumerate(texts):
        c = chip(s, f, *(colors or ((47, 134, 214, 140), (47, 134, 214, 31))))
        if cx > x and cx + c.width > x + width:
            cx, cy = x, cy + row_h + gap
            row_h = 0
        rise(frame, c, cx, cy, t, first_delay + i * 0.12)
        cx += c.width + gap
        row_h = max(row_h, c.height)
    return cy + row_h


def shot_scene(frame, sc, t):
    left = sc["side"] == "l"
    tx = (64 if left else 1280 - 64 - 380) * S
    tw = 380 * S
    # text column, vertically centred
    k = label(sc["k"], F_K, ORANGE)
    h_lines = [label(line, F_H2, INK) for line in wrap(sc["h"], F_H2, tw)]
    lh = 56 * S
    chip_rows_h = chips_height(sc["chips"], tw)
    total = k.height + 18 * S + lh * len(h_lines) + 18 * S + chip_rows_h
    y = (H - total) / 2
    rise(frame, k, tx, y, t, 0)
    y += k.height + 18 * S
    for line in h_lines:
        rise(frame, line, tx, y, t, 0.12)
        y += lh
    chips_flow(frame, sc["chips"], tx, y + 18 * S, tw, t, 0.45)
    # the screen: slides in, slow zoom, optional crossfade to a second image
    sw, sh = round(760 * S), round(475 * S)
    sx = (1280 - 40 - 760) * S if left else 40 * S
    sy = 112 * S
    p = anim(t, 0, 1.0)
    slide = (1 - p) * 60 * S * (1 if left else -1)
    z = 1 + 0.14 * min(t / sc["t"], 1)
    imgs = [IMAGES[n] for n in sc["shots"]]
    view = kenburns(imgs[0], sw, sh, z, sc["focus"])
    if len(imgs) > 1:
        q = min(max((t / sc["t"] - 0.48) / 0.08, 0), 1)
        if q > 0:
            view = Image.blend(view, kenburns(imgs[1], sw, sh, z, sc["focus"]), q)
    scale = 0.97 + 0.03 * p
    vw, vh = round(sw * scale), round(sh * scale)
    view = view.resize((vw, vh), Image.BILINEAR) if scale < 1 else view
    shadow = Image.new("RGBA", (vw + 80, vh + 80), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle([40, 52, vw + 40, vh + 40], radius=14, fill=(0, 0, 0, 120))
    from PIL import ImageFilter
    shadow = shadow.filter(ImageFilter.GaussianBlur(22))
    ox, oy = sx + slide + (sw - vw) / 2, sy + (sh - vh) / 2
    paste_fade(frame, shadow, ox - 40, oy - 40, p)
    mask = Image.new("L", (vw, vh), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, vw - 1, vh - 1], radius=round(10 * S), fill=round(255 * p))
    frame.paste(view, (round(ox), round(oy)), mask)
    ImageDraw.Draw(frame, "RGBA").rounded_rectangle([ox, oy, ox + vw - 1, oy + vh - 1], radius=round(10 * S), outline=(255, 255, 255, round(30 * p)))
    # dimension line under the screen
    dim_layer = dimension(sc["dim"], sw)
    rise(frame, dim_layer, sx, 604 * S, t, 0.6, 0.8)


def chips_height(texts, width):
    gap = 8 * S
    cx, rows, row_h = 0, 1, 0
    for s in texts:
        c = chip(s, F_CHIP, (0, 0, 0, 0), (0, 0, 0, 0))
        if cx > 0 and cx + c.width > width:
            cx, rows = 0, rows + 1
        cx += c.width + gap
        row_h = c.height
    return rows * row_h + (rows - 1) * gap


def kenburns(img, w, h, z, focus):
    fx, fy = focus
    cw, ch = img.width / z, img.height / z
    # keep the focus point fixed on screen while zooming (transform-origin)
    x0 = fx * img.width * (1 - 1 / z)
    y0 = fy * img.height * (1 - 1 / z)
    return img.resize((w, h), Image.LANCZOS, box=(x0, y0, x0 + cw, y0 + ch))


def dimension(text, width):
    h = round(24 * S)
    box = F_DIM.getbbox(text)
    def draw(d):
        mid = h // 2
        d.line([(0, mid), (width, mid)], fill=SOFT, width=1)
        d.line([(0, 0), (0, h)], fill=SOFT, width=1)
        d.line([(width - 1, 0), (width - 1, h)], fill=SOFT, width=1)
        tw = box[2] + 20 * S
        x = (width - tw) / 2
        d.rectangle([x, 0, x + tw, h], fill=BG)
        d.text((x + 10 * S, mid - (box[1] + box[3]) / 2), text, font=F_DIM, fill=SOFT)
    return text_layer(draw, (width, h + 1))


def poly_partial(d, pts, frac, color, width):
    lens = [math.dist(a, b) for a, b in zip(pts, pts[1:])]
    left = sum(lens) * frac
    out = [pts[0]]
    for (a, b), L in zip(zip(pts, pts[1:]), lens):
        if left <= 0:
            break
        if left >= L:
            out.append(b)
        else:
            r = left / L
            out.append((a[0] + (b[0] - a[0]) * r, a[1] + (b[1] - a[1]) * r))
        left -= L
    if len(out) > 1:
        d.line([(x * S, y * S) for x, y in out], fill=color, width=width, joint="curve")


def ink(frame, t, paths):
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for i, (pts, color) in enumerate(paths):
        delay = [0, 0.4, 0.8][i] if i < 3 else 1.1
        frac = ease((t - delay) / 2.2)
        if frac > 0:
            poly_partial(d, pts, frac, color + (140,), max(2, round(2 * S)))
    frame.alpha_composite(layer)


def circle(cx, cy, r, n=120):
    return [(cx + r * math.cos(2 * math.pi * i / n - math.pi / 2), cy + r * math.sin(2 * math.pi * i / n - math.pi / 2)) for i in range(n + 1)]


def centred(frame, layer, y, t, delay):
    rise(frame, layer, (W - layer.width) / 2, y, t, delay, 0.9)


def logo():
    a, b = "Project", "CAD"
    wa = F_LOGO.getlength(a)
    box = F_LOGO.getbbox(a + b)
    def draw(d):
        d.text((0, -box[1]), a, font=F_LOGO, fill=INK)
        d.text((wa, -box[1]), b, font=F_LOGO, fill=BLUE)
    return text_layer(draw, (math.ceil(F_LOGO.getlength(a + b)) + 4, box[3] - box[1] + 8))


def intro(frame, t):
    ink(frame, t, [
        ([(300, 150), (980, 150), (980, 570), (300, 570), (300, 150)], BLUE),
        (circle(640, 360, 118), BLUE),
        ([(300, 620), (980, 620)], BLUE),
        ([(1030, 150), (1030, 570)], ORANGE),
        ([(640, 210), (640, 510)], BLUE),
        ([(490, 360), (790, 360)], BLUE),
    ])
    lg = logo()
    centred(frame, lg, H / 2 - lg.height * 0.75, t, 0)
    centred(frame, label("Do esboço à análise, num só programa.", F_SUB, SOFT), H / 2 + 50 * S, t, 1.2)


def formats(frame, t):
    h = label("Conversa com as suas outras ferramentas", F_H2, INK)
    centred(frame, h, 190 * S, t, 0.12)
    x0, x1 = (W - 900 * S) / 2, (W - 900 * S) / 2 + 228 * S
    rows = [("Importa", ["DXF", "SVG", "STL", "OBJ"], 0, None),
            ("Exporta", ["DXF", "SVG", "PDF", "STL", "OBJ", "STEP", "glTF", "3MF", "IFC"], 4, ((242, 157, 42, 153), (242, 157, 42, 31)))]
    y = 310 * S
    for name, items, first, colors in rows:
        rise(frame, label(name, F_FMT_B, SOFT), x0, y + 10 * S, t, 1.2, 0.9)
        bottom = chips_flow(frame, items, x1, y, 672 * S, t, 0.45 + first * 0.12, F_FMT, colors)
        y = bottom + 30 * S
    rise(frame, label("Plugins", F_FMT_B, SOFT), x0, y + 4 * S, t, 1.2, 0.9)
    rise(frame, label("Programas externos editam o projeto pelo protocolo MCP.", F_P, SOFT), x1, y + 6 * S, t, 1.2, 0.9)


def outro(frame, t):
    ink(frame, t, [([(200, 560), (1080, 560)], BLUE), ([(200, 170), (1080, 170)], ORANGE)])
    lg = logo()
    y = 230 * S
    centred(frame, lg, y, t, 0)
    centred(frame, label("Desenhe. Modele. Monte. Analise.", F_SUB, SOFT), y + lg.height + 26 * S, t, 1.2)
    centred(frame, label("Grátis e de código aberto (MIT) · Windows, Linux e macOS", F_P, SOFT), y + lg.height + 80 * S, t, 1.2)
    url = label("github.com/lucas-s-b/ProjectCAD", F_URL, INK)
    url2 = Image.new("RGBA", (url.width, url.height + round(6 * S)), (0, 0, 0, 0))
    url2.alpha_composite(url)
    ImageDraw.Draw(url2).line([(0, url2.height - 2), (url.width, url2.height - 2)], fill=ORANGE, width=max(2, round(2 * S)))
    centred(frame, url2, y + lg.height + 130 * S, t, 1.2)


def render(sc, t):
    frame = BASE.convert("RGBA")
    {"intro": intro, "formats": formats, "outro": outro}.get(sc["kind"], lambda f, tt: shot_scene(f, sc, tt))(frame, t)
    return frame.convert("RGB")


def main():
    total = sum(s["t"] for s in SCENES)
    cmd = [imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24",
           "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "slow", "-crf", "18",
           "-pix_fmt", "yuv420p", "-movflags", "+faststart", OUT]
    enc = subprocess.Popen(cmd, stdin=subprocess.PIPE)
    start = 0.0
    prev_last = None
    for i, sc in enumerate(SCENES):
        n = round(sc["t"] * FPS)
        for f in range(n):
            t = f / FPS
            frame = render(sc, t)
            if prev_last is not None and t < FADE:  # crossfade from the previous scene's last frame
                frame = Image.blend(prev_last, frame, t / FADE)
            enc.stdin.write(frame.tobytes())
        prev_last = render(sc, sc["t"])
        start += sc["t"]
        print(f"scene {i + 1}/{len(SCENES)} done ({start:.0f}/{total} s)", flush=True)
    enc.stdin.close()
    if enc.wait() != 0:
        sys.exit("ffmpeg failed")
    print(OUT)


if __name__ == "__main__":
    main()
