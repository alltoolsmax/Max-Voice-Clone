#!/usr/bin/env python3
"""Max Voice Clone: build the app icon set (and the labelled API/MCP/SERVER variants) from the brand logo
tools/release/brand/logo.png into tools/release/icons/ and crates/desktop/assets/:
``python tools/release/make_brand_icons.py`` (needs Pillow)."""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
LOGO = Path(__file__).resolve().parent / "brand" / "logo.png"
OUT = Path(__file__).resolve().parent / "icons"
ASSETS = ROOT / "crates" / "desktop" / "assets"
FONT = ASSETS / "fonts" / "NotoSans-Bold.ttf"
PNG_SIZES = (16, 32, 48, 64, 128, 256, 512, 1024)
LABELS = {"api": ("API", 0.24, False), "mcp": ("MCP", 0.24, True), "server": ("SERVER", 0.16, True)}
LABEL_SIZES = (16, 24, 32, 48, 64, 256)
LABEL_MIN = 32


def sized(img: Image.Image, n: int) -> Image.Image:
    out = img.resize((n, n), Image.LANCZOS)
    if n <= 64:
        out = out.filter(ImageFilter.UnsharpMask(radius=1, percent=60, threshold=2))
    return out


def labelled(icon: Image.Image, label: str, font_size: float) -> Image.Image:
    s = icon.width
    font = ImageFont.truetype(str(FONT), int(s * font_size))
    out = icon.copy()
    draw = ImageDraw.Draw(out)
    left, top, right, bottom = draw.textbbox((0, 0), label, font=font)
    w, h = right - left, bottom - top
    cx, cy = s / 2, s * 0.76
    pad_x, pad_y = s * 0.05, s * 0.035
    pill = (cx - w / 2 - pad_x, cy - h / 2 - pad_y, cx + w / 2 + pad_x, cy + h / 2 + pad_y)
    draw.rounded_rectangle(pill, radius=(pill[3] - pill[1]) / 2, fill=(14, 18, 60, 235), outline=(160, 120, 255, 255),
                           width=max(1, int(s * 0.008)))
    draw.text((cx - w / 2 - left, cy - h / 2 - top), label, font=font, fill=(255, 255, 255, 255))
    return out


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    logo = Image.open(LOGO).convert("RGBA")
    big = logo.resize((1024, 1024), Image.LANCZOS)
    images = {n: sized(big, n) for n in PNG_SIZES}
    for n, im in images.items():
        im.save(OUT / f"icon_{n}x{n}.png")
    images[1024].save(OUT / "icon.png")
    images[256].save(OUT / "icon.ico", sizes=[(n, n) for n in (16, 32, 48, 64, 128, 256)])
    images[1024].save(OUT / "icon.icns", sizes=[(n, n) for n in (16, 32, 64, 128, 256, 512, 1024)])
    images[512].save(ASSETS / "icon.png")
    images[256].save(ASSETS / "icon.ico", sizes=[(n, n) for n in (16, 32, 48, 64, 128, 256)])

    for name, (label, font_size, ico) in LABELS.items():
        lab = labelled(big, label, font_size)
        sizes = {n: sized(lab, n) if n >= LABEL_MIN else sized(big, n) for n in LABEL_SIZES}
        for n, im in sizes.items():
            im.save(OUT / f"{name}_{n}x{n}.png")
        if ico:
            sizes[256].save(OUT / f"{name}.ico", sizes=[(n, n) for n in LABEL_SIZES],
                            append_images=[sizes[n] for n in LABEL_SIZES if n != 256])
    print(f"wrote icons to {OUT} and {ASSETS}")


if __name__ == "__main__":
    main()
