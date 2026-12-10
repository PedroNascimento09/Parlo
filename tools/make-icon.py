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
WAVE_HEIGHT = 116
WAVE_BARS = 74
WAVE_BAR = 3
WAVE_GAP = 3.3
STRIDE = 14
THICKNESS = 80
GAP = 20
ICO_SIZES = (16, 24, 32, 48, 64, 128, 256)


def wave_height(at):
    words = math.pow(abs(math.sin(at * math.pi * 2.7 + 0.55)), 0.62)
    syllables = 0.6 + 0.4 * abs(math.sin(at * math.pi * 9.1 + 1.1))
    grain = 0.9 + 0.1 * math.sin(at * 143.7) * math.sin(at * 57.3 + 0.9)
    edge = min(1.0, at / 0.05, (1.0 - at) / 0.05)
    return max(0.012, words * syllables * grain * max(0.0, edge))


def wave_reaches():
    middle = WAVE_HEIGHT / 2
    reaches = []
    for index in range(WAVE_BARS):
        at = (index + 0.5) / WAVE_BARS
        jitter = 0.84 + 0.16 * abs(math.sin(index * 12.9898 + 4.1) * math.sin(index * 4.7 + 1.3))
        reach = max(3.0, math.pow(wave_height(at) * jitter, 1.05) * middle * 1.62)
        reaches.append(reach)
    return reaches


def selected_bars():
    reaches = wave_reaches()
    chosen = list(range(0, WAVE_BARS, STRIDE))
    if chosen[-1] != WAVE_BARS - 1:
        chosen.append(WAVE_BARS - 1)
    return [reaches[i] for i in chosen if reaches[i] >= 8]


def tile():
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    shape = Image.new("L", (SIZE, SIZE), 0)
    ImageDraw.Draw(shape).rounded_rectangle((0, 0, SIZE - 1, SIZE - 1), radius=RADIUS, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), PAPER + (255,)), (0, 0), shape)
    return image, shape


def mark():
    image, _ = tile()
    reaches = selected_bars()
    count = len(reaches)
    total = count * THICKNESS + (count - 1) * GAP
    start_y = (SIZE - total) // 2
    layer = Image.new("L", (SIZE, SIZE), 0)
    draw = ImageDraw.Draw(layer)
    scale = (SIZE * 0.72) / WAVE_HEIGHT
    for i, reach in enumerate(reaches):
        y = start_y + i * (THICKNESS + GAP)
        half = int(reach * scale)
        x1 = (SIZE // 2) - half
        x2 = (SIZE // 2) + half
        draw.rounded_rectangle((x1, y, x2, y + THICKNESS), radius=THICKNESS // 2, fill=255)
    image.paste(Image.new("RGBA", (SIZE, SIZE), INK + (255,)), (0, 0), layer)
    return image


def mark_svg():
    ink = "#%02x%02x%02x" % INK
    paper = "#%02x%02x%02x" % PAPER
    reaches = selected_bars()
    count = len(reaches)
    total = count * THICKNESS + (count - 1) * GAP
    start_y = (SIZE - total) // 2
    scale = (SIZE * 0.72) / WAVE_HEIGHT
    rects = ""
    for i, reach in enumerate(reaches):
        y = start_y + i * (THICKNESS + GAP)
        half = int(reach * scale)
        x1 = (SIZE // 2) - half
        x2 = (SIZE // 2) + half
        rects += f'  <rect x="{x1}" y="{y}" width="{x2 - x1}" height="{THICKNESS}" rx="{THICKNESS // 2}"/>\n'
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIZE} {SIZE}" role="img" aria-label="Parlo">\n'
        f' <rect width="{SIZE}" height="{SIZE}" rx="{RADIUS}" fill="{paper}"/>\n'
        f' <g fill="{ink}">\n{rects} </g>\n</svg>\n'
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
