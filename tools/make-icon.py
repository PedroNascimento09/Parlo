# SPDX-License-Identifier: AGPL-3.0-only
import struct
import sys
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

SIZE = 1024
PAPER = (255, 255, 255)
INK = (20, 20, 20)
RADIUS = 224
FONT = Path("C:/Windows/Fonts/palab.ttf")
CAP = 640
SMALL_CAP = 700
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)
DETAILED_FROM = 48
RENDER = 1200


def glyph(cap):
    font = ImageFont.truetype(str(FONT), RENDER)
    image = Image.new("L", (RENDER * 2, RENDER * 2), 0)
    ImageDraw.Draw(image).text((RENDER // 2, RENDER // 2), "P", font=font, fill=255)
    ink = image.getbbox()
    letter = image.crop(ink)
    scale = cap / letter.height
    width = round(letter.width * scale)
    return letter.resize((width, cap), Image.LANCZOS)


def tile():
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shape = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shape).rounded_rectangle((0, 0, SIZE - 1, SIZE - 1), radius=RADIUS, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), PAPER + (255,)), (0, 0), shape)
    return image, shape


def mark(cap):
    image, _ = tile()
    letter = glyph(cap)
    top = (SIZE - letter.height) // 2
    left = (SIZE - letter.width) // 2
    image.paste(Image.new("RGBA", letter.size, INK + (255,)), (left, top), letter)
    return image


def mark_svg():
    ink = "#%02x%02x%02x" % INK
    paper = "#%02x%02x%02x" % PAPER
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="Parlo">\n'
        f' <rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="{paper}"/>\n'
        f' <text x="{SIZE // 2}" y="{SIZE // 2}" fill="{ink}" font-family="Palatino Linotype, Palatino, Georgia, serif" '
        f'font-size="{CAP * 1.6:.0f}" font-weight="700" text-anchor="middle" dominant-baseline="central">P</text>\n'
        "</svg>\n"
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
    large = mark(CAP)
    small = mark(SMALL_CAP)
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
