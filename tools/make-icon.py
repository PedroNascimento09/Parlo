# SPDX-License-Identifier: AGPL-3.0-only
import struct
import sys
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

SIZE = 1024
SCALE = 4
NIGHT_TOP = (27, 30, 27)
NIGHT_BOTTOM = (13, 15, 13)
GLOW = (127, 168, 122)
LIGHT = (234, 244, 228)
DEEP = (134, 173, 128)
SMALL_LIGHT = (223, 238, 218)
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
DETAILED_FROM = 48
RADIUS = 224
STEM = (322, 232, 462, 792)
BOWL = (322, 232, 702, 612)
STROKE = 140
SMALL_STROKE = 164


def vertical_gradient(top, bottom):
    image = Image.new("RGB", (1, SIZE), top)
    pixels = image.load()
    for y in range(SIZE):
        ratio = y / (SIZE - 1)
        pixels[0, y] = tuple(round(top[i] + (bottom[i] - top[i]) * ratio) for i in range(3))
    return image.resize((SIZE, SIZE))


def glyph_mask(scale, stroke=STROKE):
    size = SIZE * scale
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    unit = scale
    draw.rounded_rectangle(
        tuple(value * unit for value in STEM),
        radius=(STEM[2] - STEM[0]) // 2 * unit,
        fill=255,
    )
    draw.ellipse(tuple(value * unit for value in BOWL), outline=255, width=stroke * unit)
    return mask.resize((SIZE, SIZE), Image.LANCZOS)


def tile():
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shape = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shape).rounded_rectangle((0, 0, SIZE - 1, SIZE - 1), radius=RADIUS, fill=255)
    image.paste(vertical_gradient(NIGHT_TOP, NIGHT_BOTTOM), (0, 0), shape)
    light = Image.radial_gradient("L").resize((SIZE, SIZE), Image.BICUBIC)
    light = light.point(lambda value: max(0, 210 - value) * 18 // 255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), (255, 255, 255, 255)), (0, 0), Image.composite(light, Image.new("L", (SIZE, SIZE), 0), shape))
    rim = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(rim).rounded_rectangle((1, 1, SIZE - 2, SIZE - 2), radius=RADIUS, outline=255, width=3)
    image.paste(Image.new("RGBA", (SIZE, SIZE), (255, 255, 255, 255)), (0, 0), Image.composite(rim.point(lambda value: value * 22 // 255), Image.new("L", (SIZE, SIZE), 0), shape))
    return image, shape


def detailed():
    image, shape = tile()
    mask = glyph_mask(SCALE)
    glow = mask.filter(ImageFilter.GaussianBlur(70)).point(lambda value: value * 0.55)
    image.paste(Image.new("RGBA", (SIZE, SIZE), GLOW + (255,)), (0, 0), Image.composite(glow, Image.new("L", (SIZE, SIZE), 0), shape))
    fill = vertical_gradient(LIGHT, DEEP)
    image.paste(fill, (0, 0), mask)
    return image


def solid():
    image, shape = tile()
    mask = glyph_mask(1, SMALL_STROKE)
    image.paste(Image.new("RGBA", (SIZE, SIZE), SMALL_LIGHT + (255,)), (0, 0), mask)
    return image


def mark_svg():
    light = "#%02x%02x%02x" % LIGHT
    deep = "#%02x%02x%02x" % DEEP
    top = "#%02x%02x%02x" % NIGHT_TOP
    bottom = "#%02x%02x%02x" % NIGHT_BOTTOM
    stem = STEM
    bowl = BOWL
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="Parlo">\n'
        f' <defs><linearGradient id="tile" x1="0" y1="0" x2="0" y2="1">'
        f'<stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>'
        f'<linearGradient id="mark" x1="0" y1="0" x2="0" y2="1">'
        f'<stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{deep}"/></linearGradient></defs>\n'
        f' <rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="url(#tile)"/>\n'
        f' <g fill="none" stroke="url(#mark)" stroke-width="{STROKE}">\n'
        f'  <path d="M{stem[0] + STROKE // 2} {stem[1] + STROKE // 2}V{stem[3] - STROKE // 2}" stroke-linecap="round"/>\n'
        f'  <ellipse cx="{(bowl[0] + bowl[2]) / 2}" cy="{(bowl[1] + bowl[3]) / 2}" '
        f'rx="{(bowl[2] - bowl[0]) / 2 - STROKE / 2}" ry="{(bowl[3] - bowl[1]) / 2 - STROKE / 2}"/>\n'
        f" </g>\n</svg>\n"
    )


def write_ico(path, small, large):
    frames = [
        (size, (small if size < DETAILED_FROM else large).resize((size, size), Image.LANCZOS))
        for size in ICO_SIZES
    ]
    header = struct.pack("<HHH", 0, 1, len(frames))
    entries = b""
    blobs = b""
    offset = 6 + 16 * len(frames)
    for size, frame in frames:
        buffer = BytesIO()
        frame.save(buffer, format="PNG")
        blob = buffer.getvalue()
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
        blobs += blob
    path.write_bytes(header + entries + blobs)


def main() -> int:
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "assets")
    out.mkdir(parents=True, exist_ok=True)
    large = detailed()
    small = solid()
    large.resize((512, 512), Image.LANCZOS).save(out / "parlo.png")
    large.resize((256, 256), Image.LANCZOS).save(out / "parlo-256.png")
    write_ico(out / "parlo.ico", small, large)
    (out / "parlo-mark.svg").write_text(mark_svg(), encoding="utf-8")
    icon_dir = out / "icons"
    icon_dir.mkdir(parents=True, exist_ok=True)
    for size in ICO_SIZES:
        frame = (small if size < DETAILED_FROM else large).resize((size, size), Image.LANCZOS)
        frame.save(icon_dir / f"parlo-{size}.png")
    print(f"wrote {out / 'parlo.png'}, {out / 'parlo-256.png'}, {out / 'parlo.ico'}, {out / 'parlo-mark.svg'}, {icon_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
