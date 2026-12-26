#!/usr/bin/env python3
"""Generate application/tray icons for Tauri (Windows .ico, macOS .icns, PNGs)."""
from io import BytesIO
from PIL import Image, ImageDraw, ImageFont
import os
import struct

ROOT = os.path.join(os.path.dirname(__file__), "..")
OUT = os.path.join(ROOT, "src-tauri", "icons")
UI_OUT = os.path.join(ROOT, "ui")
TRAY_OUT = os.path.join(OUT, "tray")
WHITE = (255, 255, 255, 255)


def draw_panes(img, color, inset=None, gap=None):
    s = img.size[0]
    inset = inset if inset is not None else max(2, round(s * 0.14))
    gap = gap if gap is not None else max(1, round(s * 0.06))
    d = ImageDraw.Draw(img)
    cell_w = (s - 2 * inset - gap) / 2
    cell_h = (s - 2 * inset - gap) / 2
    r = max(1, round(s * 0.05))
    for row in range(2):
        for col in range(2):
            x0 = inset + col * (cell_w + gap)
            y0 = inset + row * (cell_h + gap)
            d.rounded_rectangle([x0, y0, x0 + cell_w, y0 + cell_h], radius=r, fill=color)


def color_icon(size):
    w, h = size
    bg = Image.new("RGBA", size, (0, 0, 0, 0))
    mask = Image.new("L", size, 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, w - 1, h - 1], radius=max(2, round(w * 0.22)), fill=255
    )
    grad = Image.new("RGBA", size)
    px = grad.load()
    for y in range(h):
        t = y / max(1, h - 1)
        r = int(37 + (6 - 37) * t)
        g = int(99 + (182 - 99) * t)
        b = int(235 + (212 - 235) * t)
        for x in range(w):
            px[x, y] = (r, g, b, 255)
    bg.paste(grad, (0, 0), mask)
    draw_panes(bg, (255, 255, 255, 255), inset=round(w * 0.18), gap=round(w * 0.075))
    return bg


def png_bytes(img, size):
    buf = BytesIO()
    img.resize((size, size), Image.LANCZOS).save(buf, format="PNG")
    return buf.getvalue()


def write_icns(path, img):
    # type -> pixel size (PNG-based ICNS entries)
    entries = [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"icp6", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic09", 512),
        (b"ic13", 256),
        (b"ic14", 512),
    ]
    chunks = []
    for kind, size in entries:
        data = png_bytes(img, size)
        chunks.append(kind + struct.pack(">I", len(data) + 8) + data)
    body = b"".join(chunks)
    with open(path, "wb") as f:
        f.write(b"icns" + struct.pack(">I", len(body) + 8) + body)


# ---------------------------------------------------------------------------
# Tray menu icons (32x32 RGBA, drawn at 128x128 then downsampled)
# ---------------------------------------------------------------------------

TRAY_CANVAS = 128
TRAY_SIZE = 32


def tray_badge(color):
    img = Image.new("RGBA", (TRAY_CANVAS, TRAY_CANVAS), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle(
        [0, 0, TRAY_CANVAS - 1, TRAY_CANVAS - 1],
        radius=round(TRAY_CANVAS * 0.24),
        fill=color + (255,),
    )
    return img


def rounded_line(d, p0, p1, width, fill):
    r = width / 2
    d.line([p0, p1], fill=fill, width=round(width))
    for x, y in (p0, p1):
        d.ellipse([x - r, y - r, x + r, y + r], fill=fill)


def save_tray_icon(name, img):
    os.makedirs(TRAY_OUT, exist_ok=True)
    img = img.resize((TRAY_SIZE, TRAY_SIZE), Image.LANCZOS)
    img.save(os.path.join(TRAY_OUT, name + ".png"))


def load_font(candidates, size):
    for path in candidates:
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size)
            except OSError:
                pass
    return ImageFont.load_default(size=size)


LATIN_FONTS = [
    "C:/Windows/Fonts/segoeuib.ttf",
    "C:/Windows/Fonts/arialbd.ttf",
    "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
]
CJK_FONTS = [
    "C:/Windows/Fonts/msyhbd.ttc",
    "C:/Windows/Fonts/msyh.ttc",
    "C:/Windows/Fonts/simhei.ttf",
    "/System/Library/Fonts/PingFang.ttc",
    "/System/Library/Fonts/STHeiti Medium.ttc",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Bold.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
]


def draw_label_icon(name, color, text, cjk=False):
    img = tray_badge(color)
    d = ImageDraw.Draw(img)
    fonts = CJK_FONTS if cjk else LATIN_FONTS
    max_w = TRAY_CANVAS * (0.62 if cjk else 0.66)
    max_h = TRAY_CANVAS * (0.60 if cjk else 0.40)
    size = TRAY_CANVAS
    font = load_font(fonts, size)
    while size > 10:
        font = load_font(fonts, size)
        box = d.textbbox((0, 0), text, font=font)
        if box[2] - box[0] <= max_w and box[3] - box[1] <= max_h:
            break
        size -= 2
    box = d.textbbox((0, 0), text, font=font)
    x = (TRAY_CANVAS - (box[2] - box[0])) / 2 - box[0]
    y = (TRAY_CANVAS - (box[3] - box[1])) / 2 - box[1]
    d.text((x, y), text, font=font, fill=WHITE)
    save_tray_icon(name, img)


def draw_tray_icons():
    # Version: app logo
    save_tray_icon("version", color_icon((TRAY_CANVAS, TRAY_CANVAS)))

    # Open settings: sliders
    img = tray_badge((37, 99, 235))
    d = ImageDraw.Draw(img)
    for y, knob in ((0.30, 0.38), (0.50, 0.64), (0.70, 0.45)):
        yy = TRAY_CANVAS * y
        rounded_line(d, (TRAY_CANVAS * 0.20, yy), (TRAY_CANVAS * 0.80, yy), TRAY_CANVAS * 0.058, WHITE)
        kx = TRAY_CANVAS * knob
        kr = TRAY_CANVAS * 0.095
        d.ellipse([kx - kr, yy - kr, kx + kr, yy + kr], fill=(37, 99, 235, 255), outline=WHITE, width=round(TRAY_CANVAS * 0.055))
    save_tray_icon("settings", img)

    # Show guides: four panes
    img = tray_badge((8, 145, 178))
    draw_panes(
        img,
        WHITE,
        inset=round(TRAY_CANVAS * 0.20),
        gap=round(TRAY_CANVAS * 0.075),
    )
    save_tray_icon("guides", img)

    # Theme submenu: contrast circle
    img = tray_badge((124, 58, 237))
    d = ImageDraw.Draw(img)
    c = TRAY_CANVAS / 2
    r = TRAY_CANVAS * 0.27
    d.ellipse([c - r, c - r, c + r, c + r], fill=WHITE)
    d.pieslice([c - r, c - r, c + r, c + r], start=-90, end=90, fill=(124, 58, 237, 255))
    d.ellipse([c - r, c - r, c + r, c + r], outline=WHITE, width=round(TRAY_CANVAS * 0.055))
    save_tray_icon("theme", img)

    # Dark theme: crescent moon and star
    img = tray_badge((79, 70, 229))
    d = ImageDraw.Draw(img)
    cx, cy, mr = TRAY_CANVAS * 0.47, TRAY_CANVAS * 0.53, TRAY_CANVAS * 0.26
    d.ellipse([cx - mr, cy - mr, cx + mr, cy + mr], fill=WHITE)
    ox, oy, orr = TRAY_CANVAS * 0.64, TRAY_CANVAS * 0.40, TRAY_CANVAS * 0.23
    d.ellipse([ox - orr, oy - orr, ox + orr, oy + orr], fill=(79, 70, 229, 255))
    sx, sy, sr = TRAY_CANVAS * 0.76, TRAY_CANVAS * 0.26, TRAY_CANVAS * 0.045
    d.ellipse([sx - sr, sy - sr, sx + sr, sy + sr], fill=WHITE)
    save_tray_icon("theme-dark", img)

    # Light theme: sun
    img = tray_badge((217, 119, 6))
    d = ImageDraw.Draw(img)
    c = TRAY_CANVAS / 2
    sr = TRAY_CANVAS * 0.14
    d.ellipse([c - sr, c - sr, c + sr, c + sr], fill=WHITE)
    import math

    for i in range(8):
        a = i * math.pi / 4
        p0 = (c + math.cos(a) * TRAY_CANVAS * 0.235, c + math.sin(a) * TRAY_CANVAS * 0.235)
        p1 = (c + math.cos(a) * TRAY_CANVAS * 0.33, c + math.sin(a) * TRAY_CANVAS * 0.33)
        rounded_line(d, p0, p1, TRAY_CANVAS * 0.062, WHITE)
    save_tray_icon("theme-light", img)

    # Language submenu: globe
    img = tray_badge((13, 148, 136))
    d = ImageDraw.Draw(img)
    c = TRAY_CANVAS / 2
    r = TRAY_CANVAS * 0.275
    d.ellipse([c - r, c - r, c + r, c + r], outline=WHITE, width=round(TRAY_CANVAS * 0.065))
    erx = TRAY_CANVAS * 0.13
    d.ellipse([c - erx, c - r, c + erx, c + r], outline=WHITE, width=round(TRAY_CANVAS * 0.055))
    rounded_line(d, (c - r, c), (c + r, c), TRAY_CANVAS * 0.055, WHITE)
    save_tray_icon("language", img)

    # Language options: native label badges
    draw_label_icon("lang-zh-cn", (220, 38, 38), "简", cjk=True)
    draw_label_icon("lang-zh-tw", (234, 88, 12), "繁", cjk=True)
    draw_label_icon("lang-en", (37, 99, 235), "EN")
    draw_label_icon("lang-ja", (219, 39, 119), "日", cjk=True)
    draw_label_icon("lang-es", (22, 163, 74), "ES")

    # Quit: power symbol
    img = tray_badge((185, 28, 28))
    d = ImageDraw.Draw(img)
    c = TRAY_CANVAS / 2
    r = TRAY_CANVAS * 0.255
    width = round(TRAY_CANVAS * 0.072)
    d.arc(
        [c - r, c - r, c + r, c + r],
        start=300,
        end=240,
        fill=WHITE,
        width=width,
    )
    rounded_line(d, (c, TRAY_CANVAS * 0.20), (c, TRAY_CANVAS * 0.50), width, WHITE)
    save_tray_icon("quit", img)


def main():
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(UI_OUT, exist_ok=True)
    big = color_icon((1024, 1024))
    big.resize((512, 512), Image.LANCZOS).save(os.path.join(OUT, "icon.png"))
    big.resize((32, 32), Image.LANCZOS).save(os.path.join(OUT, "32x32.png"))
    big.resize((128, 128), Image.LANCZOS).save(os.path.join(OUT, "128x128.png"))
    big.resize((256, 256), Image.LANCZOS).save(os.path.join(OUT, "128x128@2x.png"))
    big.resize((256, 256), Image.LANCZOS).save(
        os.path.join(OUT, "icon.ico"),
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)],
    )
    write_icns(os.path.join(OUT, "icon.icns"), big)
    big.resize((64, 64), Image.LANCZOS).save(os.path.join(UI_OUT, "favicon.png"))
    draw_tray_icons()
    print("icons written to", os.path.normpath(OUT))


if __name__ == "__main__":
    main()
