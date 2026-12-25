#!/usr/bin/env python3
"""Generate application/tray icons for Tauri (Windows .ico, macOS .icns, PNGs)."""
from io import BytesIO
from PIL import Image, ImageDraw
import os
import struct

ROOT = os.path.join(os.path.dirname(__file__), "..")
OUT = os.path.join(ROOT, "src-tauri", "icons")
UI_OUT = os.path.join(ROOT, "ui")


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
    print("icons written to", os.path.normpath(OUT))


if __name__ == "__main__":
    main()
