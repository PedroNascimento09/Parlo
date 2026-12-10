# SPDX-License-Identifier: AGPL-3.0-only
import struct
import sys
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw

SIZE = 1024
PAPER = (255, 255, 255)
INK = (20, 20, 20)
RADIUS = 224
LEFT = (280, 300, 400, 800)
RIGHT = (624, 300, 744, 800)
ARCH = (280, 120, 744, 560)
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)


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
    draw.chord(ARCH, start=180, end=0, fill=255)
    draw.rounded_rectangle(LEFT, radius=(LEFT[2] - LEFT[0]) // 2, fill=255)
    draw.rounded_rectangle(RIGHT, radius=(RIGHT[2] - RIGHT[0]) // 2, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), INK + (255,)), (0, 0), layer)
    return image


def mark_svg():
    ink = "#%02x%02x%02x" % INK
    paper = "#%02x%02x%02x" % PAPER
    cx = (ARCH[0] + ARCH[2]) / 2
    cy = (ARCH[1] + ARCH[3]) / 2
    r = (ARCH[2] - ARCH[0]) / 2
    x1 = cx - r
    y1 = cy
    x2 = cx + r
    y2 = cy
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="Parlo">\n'
        f' <rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="{paper}"/>\n'
        f' <g fill="{ink}">\n'
        f'  <path d="M{x1:.1f} {y1:.1f} A{r:.1f} {r:.1f} 0 0 0 {x2:.1f} {y2:.1f} Z"/>\n'
        f'  <rect x="{LEFT[0]}" y="{LEFT[1]}" width="{LEFT[2] - LEFT[0]}" height="{LEFT[3] - LEFT[1]}" rx="{(LEFT[2] - LEFT[0]) // 2}"/>\n'
        f'  <rect x="{RIGHT[0]}" y="{RIGHT[1]}" width="{RIGHT[2] - RIGHT[0]}" height="{RIGHT[3] - RIGHT[1]}" rx="{(RIGHT[2] - RIGHT[0]) // 2}"/>\n'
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
