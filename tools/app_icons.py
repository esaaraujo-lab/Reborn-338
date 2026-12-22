#!/usr/bin/env python3
"""Generate every raster app-icon derivative from the one phoenix source.

The approved source is ``site/img/icon-fenix.webp`` (1600x1600, white outside
the dark rounded tile). This writes the canonical full-bleed
``assets/app-icon.png`` (1024x1024) used by the desktop window, About,
macOS iconset, Windows ICO and Linux packages, plus the site favicons and
the Android launcher mipmaps. Run it after replacing the source artwork;
``ui-art iconset`` and ``ui-art ico`` derive their formats from the
canonical PNG, so no surface keeps a second drawing.
"""
import base64
import io
import os

from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOURCE = os.path.join(ROOT, "site", "img", "icon-fenix.webp")
CANONICAL = os.path.join(ROOT, "assets", "app-icon.png")
SITE_IMG = os.path.join(ROOT, "site", "img")
ANDROID_RES = os.path.join(ROOT, "android", "app", "src", "main", "res")
# The tile's own dark color, sampled at its top edge; the adaptive-icon
# background uses the same value (res/values/colors.xml).
BACKGROUND = (38, 40, 44)
WHITE = 25  # floodfill threshold: the amber phoenix is far from white


def canonical():
    """The phoenix tile cropped and flattened dark to every edge.

    No white border on any surface: the rounded tile's corners are filled
    with the tile's own dark color, so launchers that show the full square
    (and masks that crop it) never reveal white.
    """
    icon = Image.open(SOURCE).convert("RGBA")
    # The white corners are not one region: the dark square touches the
    # frame's edges, so each corner needs its own seed.
    for seed in [(0, 0), (icon.width - 1, 0), (0, icon.height - 1),
                 (icon.width - 1, icon.height - 1)]:
        ImageDraw.floodfill(icon, seed, (0, 0, 0, 0), thresh=WHITE)
    alpha = icon.getchannel("A").filter(ImageFilter.GaussianBlur(0.6))
    icon.putalpha(alpha)
    box = alpha.point(lambda v: 255 if v else 0).getbbox()
    tile = icon.crop(box)
    flat = Image.new("RGB", tile.size, BACKGROUND)
    flat.paste(tile, (0, 0), tile)
    return flat.convert("RGBA")


def save(image, path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    image.save(path, optimize=True)
    print(os.path.relpath(path, ROOT), image.size)


def resized(tile, size):
    return tile.resize((size, size), Image.LANCZOS)


def main():
    tile = canonical()
    save(resized(tile, 1024), CANONICAL)

    # Site / web / Live PA: the same tile at browser sizes.
    save(resized(tile, 512), os.path.join(SITE_IMG, "icon-fenix.png"))
    save(resized(tile, 32), os.path.join(SITE_IMG, "favicon-32.png"))
    save(resized(tile, 180), os.path.join(SITE_IMG, "apple-touch-icon.png"))
    # favicon.svg stays self-contained (browsers refuse external refs in an
    # SVG favicon): the 64px phoenix as a data URI.
    buf = io.BytesIO()
    resized(tile, 64).save(buf, format="PNG", optimize=True)
    b64 = base64.b64encode(buf.getvalue()).decode()
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
           f'<image width="64" height="64" href="data:image/png;base64,{b64}"/>'
           '</svg>\n')
    with open(os.path.join(SITE_IMG, "favicon.svg"), "w") as fh:
        fh.write(svg)
    print("site/img/favicon.svg", len(svg))

    # Windows: the executable icon embedded by orb-ui's build.rs and the
    # installer's icon are the same phoenix, one PNG per ICO size.
    ico_sizes = [(s, s) for s in (16, 24, 32, 48, 64, 96, 128, 256)]
    for rel in ("assets/app_icon.ico", "scripts/installer/phoenix.ico"):
        path = os.path.join(ROOT, rel)
        tile.save(path, format="ICO", sizes=ico_sizes)
        print(rel, ico_sizes)

    # Android: legacy square (dark full-bleed), round (circular mask)
    # and the adaptive foreground (108dp canvas; the tile at 82% on the
    # tile color, so the launcher mask's safe zone never cuts the wings
    # and the background stays dark to every edge).
    for density, legacy, foreground in [
        ("mdpi", 48, 108),
        ("hdpi", 72, 162),
        ("xhdpi", 96, 216),
        ("xxhdpi", 144, 324),
        ("xxxhdpi", 192, 432),
    ]:
        folder = os.path.join(ANDROID_RES, f"mipmap-{density}")
        square = resized(tile, legacy)
        save(square, os.path.join(folder, "ic_launcher.png"))
        mask = Image.new("L", (legacy, legacy), 0)
        ImageDraw.Draw(mask).ellipse((0, 0, legacy - 1, legacy - 1), fill=255)
        round_icon = square.copy()
        round_icon.putalpha(mask)
        save(round_icon, os.path.join(folder, "ic_launcher_round.png"))
        fg = Image.new("RGBA", (foreground, foreground), BACKGROUND + (255,))
        inner = round(foreground * 0.82)
        off = (foreground - inner) // 2
        fg.paste(resized(tile, inner), (off, off))
        save(fg, os.path.join(folder, "ic_launcher_foreground.png"))


if __name__ == "__main__":
    main()
