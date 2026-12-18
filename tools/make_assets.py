#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (offline, deterministic)."""
import json, math, os
from PIL import Image, ImageDraw, ImageFont

CFG = json.loads("""{"n": 1447, "name": "Solar System Scale Model", "palette": "#fbbf24", "motif": "ruler", "cards": [["Sun ball", "100 cm"], ["Earth", "0.92 cm"], ["Neptune walk", "3.2 km"], ["Scale", "1 : 1.4e9"]], "hero": [["Mercury", 0.03, "#a8a29e"], ["Venus", 0.07, "#f59e0b"], ["Earth", 0.1, "#38bdf8"], ["Mars", 0.15, "#f87171"], ["Jupiter", 0.52, "#fdba74"], ["Saturn", 0.95, "#fde68a"]]}""")
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = CFG["palette"]
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
A = rgb(ACC)
def font(size, bold=False):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def rr(d, box, r, **kw): d.rounded_rectangle(box, radius=r, **kw)

def motif(d, x, y, w, h, t):
    m = CFG["motif"]
    if m == "cards":
        names = CFG["hero"]
        cw = (w - 30) // 4
        for i, (nm, val, col) in enumerate(names):
            cx = x + i * (cw + 10); lift = int(6 * math.sin(t * 6.28 + i))
            rr(d, (cx, y + lift, cx + cw, y + h + lift), 22, fill=(17, 24, 44), outline=A if i == int(t * 4) % 4 else (45, 58, 92), width=3)
            c = rgb(col); cxm = cx + cw // 2
            d.ellipse((cxm - 46, y + 26 + lift, cxm + 46, y + 118 + lift), fill=c)
            d.ellipse((cxm - 46, y + 70 + lift, cxm + 46, y + 118 + lift), fill=tuple(v // 2 for v in c))
            d.text((cxm, y + 138 + lift), nm, font=font(24, True), fill=(240, 244, 255), anchor="ma")
            d.text((cxm, y + 172 + lift), val, font=font(34, True), fill=A, anchor="ma")
    elif m == "ruler":
        base = y + h - 70
        d.line((x, base, x + w, base), fill=A, width=4)
        for i in range(41):
            tx = x + i * w // 40
            d.line((tx, base, tx, base - (26 if i % 5 == 0 else 12)), fill=(150, 160, 190), width=2)
        for i, (nm, frac, col) in enumerate(CFG["hero"]):
            px = x + int(frac * w); c = rgb(col); r = max(7, 30 - i * 3)
            bob = int(4 * math.sin(t * 6.28 + i * 1.3))
            d.line((px, base, px, y + 90 + bob), fill=(90, 100, 140), width=2)
            d.ellipse((px - r, y + 60 + bob - r, px + r, y + 60 + bob + r), fill=c, outline=A if i == int(t * 8) % 8 else None, width=3)
            d.text((px, y + 108 + bob), nm, font=font(19, True), fill=(240, 244, 255), anchor="ma")
    elif m == "moon":
        cx, cy, r = x + w // 2, y + h // 2, min(w, h) // 2 - 8
        d.ellipse((cx - r, cy - r, cx + r, cy + r), fill=(52, 54, 62), outline=A, width=3)
        for i, (fx, fy, fr, nm) in enumerate(CFG["hero"]):
            px, py, pr = cx + int(fx * r), cy + int(fy * r), max(6, int(fr * r))
            hot = i == int(t * 8) % 8
            d.ellipse((px - pr, py - pr, px + pr, py + pr), fill=(30, 31, 38), outline=A if hot else (170, 175, 190), width=3 if hot else 2)
            d.ellipse((px - pr // 2, py - pr // 2, px + pr // 2, py + pr // 2), outline=(110, 115, 130), width=2)
            if hot: d.text((px, py - pr - 30), nm, font=font(22, True), fill=(255, 255, 255), anchor="ma")
    elif m == "layers":
        bands = CFG["hero"]; bh = h // len(bands)
        for i, (nm, col) in enumerate(bands):
            yy = y + i * bh; c = rgb(col)
            shift = int(14 * math.sin(t * 6.28 + i * 1.1))
            d.rounded_rectangle((x + shift, yy + 3, x + w + shift, yy + bh - 3), radius=16, fill=c)
            d.text((x + 26 + shift, yy + bh // 2), nm, font=font(24, True), fill=(20, 14, 4), anchor="lm")
        ax = x + w - 70
        d.line((ax, y + 6, ax, y + h - 6), fill=(255, 255, 255), width=3)
        py = y + int((0.5 + 0.42 * math.sin(t * 6.28)) * h)
        d.ellipse((ax - 13, py - 13, ax + 13, py + 13), fill=(255, 255, 255), outline=A, width=4)

def frame(t):
    img = Image.new("RGB", (1280, 720), (8, 11, 24))
    d = ImageDraw.Draw(img, "RGBA")
    for i in range(90):
        sx, sy = (i * 173) % 1280, (i * 97) % 720
        d.ellipse((sx, sy, sx + 3, sy + 3), fill=(120, 135, 180, 160))
    d.ellipse((-220, -320, 520, 240), fill=A + (36,))
    d.text((56, 40), f"ARA {CFG['n']}", font=font(26, True), fill=A)
    d.text((56, 76), CFG["name"], font=font(52, True), fill=(245, 247, 255))
    for i, lg in enumerate(("EN", "PT", "ES")):
        bx = 1020 + i * 72
        rr(d, (bx, 44, bx + 60, 88), 22, fill=A if i == 0 else (22, 30, 54), outline=(60, 72, 110), width=2)
        d.text((bx + 30, 66), lg, font=font(22, True), fill=(10, 12, 24) if i == 0 else (220, 226, 245), anchor="mm")
    motif(d, 56, 168, 1168, 330, t)
    cw = (1168 - 30) // 4
    for i, (label, val) in enumerate(CFG["cards"]):
        cx = 56 + i * (cw + 10)
        rr(d, (cx, 536, cx + cw, 664), 22, fill=(17, 24, 44, 235), outline=(45, 58, 92), width=2)
        d.text((cx + 24, 560), label.upper(), font=font(19, True), fill=(150, 163, 200))
        d.text((cx + 24, 594), val, font=font(40, True), fill=(245, 247, 255))
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.12).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 12).resize((800, 450)) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets/print.png assets/demo.gif")

if __name__ == "__main__":
    main()
