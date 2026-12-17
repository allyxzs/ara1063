#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Mirrors the real UI: dark glass dashboard, red accent #ff6b6b, corridor x
factor risk matrix with heat cells (speed / conflicts / darkness / exposure).
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#ff6b6b"
ACCENT2 = "#ff8f5a"
# name, mode, [speed, conflicts, darkness, exposure] factor scores, total
ROWS = [
    ("North Arterial", "car", [98, 80, 65, 45], 77.9),
    ("Central Avenue", "bus", [78, 70, 55, 73], 70.0),
    ("Market Street", "mixed", [60, 90, 40, 90], 69.5),
    ("Riverside Bike Lane", "cycling", [40, 45, 75, 33], 47.4),
    ("Hospital Crossing", "pedestrian", [48, 55, 20, 60], 46.1),
    ("Quiet School Zone", "pedestrian", [30, 15, 8, 25], 20.4),
]
COLS = ["SPEED", "CONFLICTS", "DARKNESS", "EXPOSURE"]


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def heat(v):
    if v >= 75:
        return (255, 60, 60)
    if v >= 50:
        return (255, 143, 90)
    if v >= 30:
        return (255, 198, 92)
    return (61, 220, 151)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (18, 6, 8))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(18 + int(14 * y / H), 6 + int(4 * y / H), 8 + int(8 * y / H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT) + (52,))
    d.ellipse([840, 440, 1380, 920], fill=hx(ACCENT2) + (40,))
    # top bar: brand pill + language pills
    d.rounded_rectangle([48, 34, 620, 90], 28, fill=(255, 255, 255, 18), outline=hx(ACCENT) + (110,))
    d.text((74, 48), "ARA 1063 · Urban Mobility Guardian", font=font(25, True), fill=(255, 236, 236))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 90], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 50), lab, font=font(20, True), fill=(43, 6, 6) if i == 0 else (255, 215, 215))
    d.text((52, 112), "Risk matrix by corridor and mode", font=font(32, True), fill=(255, 240, 240))
    # stat cards
    stats = [("MEAN SCORE", "55.21"), ("CRITICAL", "1 / 6"), ("WORST CORRIDOR", "North Arterial")]
    for i, (lab, val) in enumerate(stats):
        x = 48 + i * 372
        d.rounded_rectangle([x, 166, x + 352, 258], 24, fill=(255, 255, 255, 16), outline=hx(ACCENT) + (80,))
        d.text((x + 24, 182), lab, font=font(18, True), fill=hx(ACCENT))
        d.text((x + 24, 208), val, font=font(34, True), fill=(255, 255, 255))
    # matrix panel
    d.rounded_rectangle([48, 282, 1152, 706], 30, fill=(255, 255, 255, 14), outline=(255, 255, 255, 45), width=2)
    name_x, cell_w, gap = 76, 138, 10
    cols_x = [name_x + 330 + i * (cell_w + gap) for i in range(4)]
    score_x = cols_x[-1] + cell_w + gap
    d.text((name_x, 302), "CORRIDOR · MODE", font=font(17, True), fill=hx(ACCENT))
    for x, lab in zip(cols_x, COLS):
        d.text((x + 8, 302), lab, font=font(17, True), fill=hx(ACCENT))
    d.text((score_x + 8, 302), "SCORE", font=font(17, True), fill=hx(ACCENT))
    sel = int(t * len(ROWS)) % len(ROWS)
    for r, (name, mode, factors, total) in enumerate(ROWS):
        y = 336 + r * 60
        if r == sel:
            d.rounded_rectangle([64, y - 4, 1136, y + 52], 16, outline=hx(ACCENT) + (230,), width=3)
        d.text((name_x, y + 2), name, font=font(20, True), fill=(255, 240, 240))
        d.rounded_rectangle([name_x, y + 28, name_x + 118, y + 50], 11,
                            fill=hx(ACCENT) + (46,), outline=hx(ACCENT) + (130,))
        d.text((name_x + 12, y + 31), mode, font=font(15, True), fill=(255, 196, 196))
        for x, v in zip(cols_x, factors):
            col = heat(v)
            d.rounded_rectangle([x, y, x + cell_w, y + 48], 14, fill=col + (72,), outline=col + (220,), width=2)
            d.text((x + 14, y + 8), str(v), font=font(26, True), fill=(255, 255, 255))
            bw = (cell_w - 28) * v / 100.0 * (0.7 + 0.3 * t)
            d.rounded_rectangle([x + 14, y + 38, x + 14 + bw, y + 43], 3, fill=col + (235,))
        d.text((score_x + 10, y + 4), f"{total:.1f}", font=font(30, True), fill=hx(ACCENT))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.05).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 12) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=150, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
