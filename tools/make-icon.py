# SPDX-License-Identifier: AGPL-3.0-only
import struct
import sys
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
SCALE = 4
PAPER = (245, 243, 238)
INK = (20, 20, 20)
MOSS = (79, 107, 82)
RADIUS = 224
STEM = (372, 220, 501, 804)
BOWL = (220, 220, 652, 652)
STROKE = 130
SMALL_STROKE = 160
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
DETAILED_FROM = 48


def tile():
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shape = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shape).rounded_rectangle((0, 0, SIZE - 1, SIZE - 1), radius=RADIUS, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), PAPER + (255,)), (0, 0), shape)
    return image, shape


def glyph(scale, stroke):
    size = SIZE * scale
    stem = Image.new("L", (size, size), 0)
    ImageDraw.Draw(stem).rounded_rectangle(
        tuple(value * scale for value in STEM),
        radius=(STEM[2] - STEM[0]) // 2 * scale,
        fill=255,
    )
    bowl = Image.new("L", (size, size), 0)
    ImageDraw.Draw(bowl).arc(
        tuple(value * scale for value in BOWL),
        start=-90,
        end=90,
        fill=255,
        width=stroke * scale,
    )
    return (
        stem.resize((SIZE, SIZE), Image.LANCZOS),
        bowl.resize((SIZE, SIZE), Image.LANCZOS),
    )


def mark(stroke):
    image, shape = tile()
    stem, bowl = glyph(SCALE, stroke)
    image.paste(Image.new("RGBA", (SIZE, SIZE), INK + (255,)), (0, 0), stem)
    image.paste(Image.new("RGBA", (SIZE, SIZE), MOSS + (255,)), (0, 0), bowl)
    return image


def mark_svg():
    ink = "#%02x%02x%02x" % INK
    moss = "#%02x%02x%02x" % MOSS
    paper = "#%02x%02x%02x" % PAPER
    left = (BOWL[0] + BOWL[2]) / 2
    top = BOWL[1]
    bottom = BOWL[3]
    radius = (BOWL[2] - BOWL[0]) / 2
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="Parlo">\n'
        f' <rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="{paper}"/>\n'
        f' <g fill="none" stroke-width="{STROKE}" stroke-linecap="round">\n'
        f'  <path d="M{(STEM[0] + STEM[2]) / 2} {STEM[1] + STROKE / 2}V{STEM[3] - STROKE / 2}" stroke="{ink}"/>\n'
        f'  <path d="M{left} {top + STROKE / 2}A{radius - STROKE / 2} {radius - STROKE / 2} 0 0 1 {left} {bottom - STROKE / 2}" stroke="{moss}"/>\n'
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
    large = mark(STROKE)
    small = mark(SMALL_STROKE)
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
