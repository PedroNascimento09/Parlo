# SPDX-License-Identifier: AGPL-3.0-only
"""Build an English-first listening panel sheet for benchmarks/quality/panel.py.

Usage:
    python tools/panel_sheet_en.py --clips out/panel-clips --out out/panel/sheet.json

The clips folder holds one wav per line, named <line-id>.wav. The sheet lists
English lines first, then Spanish, French, German and Italian, in that order.
A missing file stops the run, so a sheet never names audio that is not there.
"""

import argparse
import json
from pathlib import Path

LINES = [
    ("en-01", "en", "The eight o'clock train leaves from platform three."),
    ("en-02", "en", "I left the blue book on the kitchen table."),
    ("en-03", "en", "Tomorrow morning we need to buy bread and fruit."),
    ("en-04", "en", "Can you send me the report before Friday?"),
    ("en-05", "en", "The meeting moved to three in the afternoon."),
    ("es-01", "es", "El tren de las ocho sale del andén tres."),
    ("fr-01", "fr", "Le train de huit heures part du quai trois."),
    ("de-01", "de", "Der Zug um acht Uhr fährt von Gleis drei ab."),
    ("it-01", "it", "Il treno delle otto parte dal binario tre."),
]


def build(clips_dir: Path) -> dict:
    clips = []
    for line_id, language, text in LINES:
        path = clips_dir / f"{line_id}-{language}.wav"
        if not path.is_file():
            raise SystemExit(f"missing clip: {path}")
        clips.append(
            {
                "id": line_id,
                "system": "parlo",
                "language": language,
                "text": text,
                "path": str(path),
            }
        )
    return {"clips": clips}


def main() -> int:
    parser = argparse.ArgumentParser(description="English-first panel sheet.")
    parser.add_argument("--clips", required=True)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    sheet = build(Path(args.clips))
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(sheet, indent=2) + "\n", encoding="utf-8")
    print(f"written to {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
