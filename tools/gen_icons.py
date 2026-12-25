#!/usr/bin/env python3
"""Generates the tray/app icons embedded into the binary."""
from PIL import Image, ImageDraw
import os

OUT = os.path.join(os.path.dirname(__file__), "..", "internal", "assets")


def rounded(size, radius, fill):
    img = Image.new("RGBA", size, (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([0, 0, size[0] - 1, size[1] - 1], radius=radius, fill=fill)
    return img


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
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, w - 1, h - 1], radius=max(2, round(w * 0.22)), fill=255)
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


def template_icon(size=32):
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw_panes(img, (0, 0, 0, 255), inset=round(size * 0.10), gap=round(size * 0.08))
    return img


def main():
    os.makedirs(OUT, exist_ok=True)
    big = color_icon((256, 256))
    big.save(os.path.join(OUT, "icon.png"))
    big.resize((64, 64), Image.LANCZOS).save(os.path.join(OUT, "icon64.png"))
    big.save(os.path.join(OUT, "icon.ico"), format="ICO",
             sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)])
    template_icon(32).save(os.path.join(OUT, "icon_template.png"))
    template_icon(64).save(os.path.join(OUT, "icon_template@2x.png"))
    print("icons written to", os.path.normpath(OUT))


if __name__ == "__main__":
    main()
