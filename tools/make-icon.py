# SPDX-License-Identifier: AGPL-3.0-only
import math
import struct
import sys
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
PAPER = (255, 255, 255)
INK = (20, 20, 20)
RADIUS = 224
BAR = (280, 220, 400, 800)
CHORD = (520, 352, 840, 672)
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
DETAILED_FROM = 48


def tile():
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shape = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shape).rounded_rectangle((0, 0, SIZE - 1, SIZE - 1), radius=RADIUS, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), PAPER + (255,)), (0, 0), shape)
    return image, shape


def mark():
    image, _ = tile()
    layer = Image.new("L", (SIZE, SIZE), 0)
    draw = ImageDraw.Draw(layer)
    draw.rounded_rectangle(BAR, radius=(BAR[2] - BAR[0]) // 2, fill=255)
    draw.chord(CHORD, start=270, end=90, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), INK + (255,)), (0, 0), layer)
    return image


def mark_svg():
    ink = "#%02x%02x%02x" % INK
    paper = "#%02x%02x%02x" % PAPER
    cx = (CHORD[0] + CHORD[2]) / 2
    cy = (CHORD[1] + CHORD[3]) / 2
    r = (CHORD[2] - CHORD[0]) / 2
    x1 = cx
    y1 = cy - r
    x2 = cx
    y2 = cy + r
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="Parlo">\n'
        f' <rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="{paper}"/>\n'
        f' <g fill="{ink}">\n'
        f'  <rect x="{BAR[0]}" y="{BAR[1]}" width="{BAR[2] - BAR[0]}" height="{BAR[3] - BAR[1]}" rx="{(BAR[2] - BAR[0]) // 2}"/>\n'
        f'  <path d="M{x1:.1f} {y1:.1f} A{r:.1f} {r:.1f} 0 0 1 {x2:.1f} {y2:.1f} Z"/>\n'
        f" </g>\n</svg>\n"
    )


def write_ico(path, image):
    frames = [(size, image.resize((size, size), Image.LANCZOS)) for size in ICO_SIZES]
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
    image = mark()
    image.resize((512, 512), Image.LANCZOS).save(out / "parlo.png")
    image.resize((256, 256), Image.LANCZOS).save(out / "parlo-256.png")
    write_ico(out / "parlo.ico", image)
    (out / "parlo-mark.svg").write_text(mark_svg(), encoding="utf-8")
    icon_dir = out / "icons"
    icon_dir.mkdir(parents=True, exist_ok=True)
    for size in ICO_SIZES:
        image.resize((size, size), Image.LANCZOS).save(icon_dir / f"parlo-{size}.png")
    print(f"wrote {out / 'parlo.png'}, {out / 'parlo-256.png'}, {out / 'parlo.ico'}, {out / 'parlo-mark.svg'}, {icon_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
