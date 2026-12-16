# SPDX-License-Identifier: AGPL-3.0-only
"""Collects listening ratings and reports a MOS proxy with a 95 percent interval."""

import argparse
import json
import math
import random
import sys
from datetime import datetime, timezone
from pathlib import Path

MIN_RATINGS = 5
SCORES = (1, 2, 3, 4, 5)
T_CRITICAL = {
    1: 12.706,
    2: 4.303,
    3: 3.182,
    4: 2.776,
    5: 2.571,
    6: 2.447,
    7: 2.365,
    8: 2.306,
    9: 2.262,
    10: 2.228,
    11: 2.201,
    12: 2.179,
    13: 2.160,
    14: 2.145,
    15: 2.131,
    16: 2.120,
    17: 2.110,
    18: 2.101,
    19: 2.093,
    20: 2.086,
    21: 2.080,
    22: 2.074,
    23: 2.069,
    24: 2.064,
    25: 2.060,
    26: 2.056,
    27: 2.052,
    28: 2.048,
    29: 2.045,
    30: 2.042,
}


def t_critical(degrees: int) -> float:
    return T_CRITICAL.get(degrees, 1.96)


def interval(values: list) -> tuple:
    count = len(values)
    if count == 0:
        raise ValueError("no ratings")
    mean = sum(values) / count
    if count == 1:
        return mean, float("inf")
    variance = sum((value - mean) ** 2 for value in values) / (count - 1)
    half = t_critical(count - 1) * math.sqrt(variance / count)
    return mean, half


def load_sheet(path: Path) -> list:
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    clips = data.get("clips") if isinstance(data, dict) else None
    if not isinstance(clips, list) or not clips:
        raise ValueError("the sheet has no clips")
    seen = set()
    for clip in clips:
        for field in ("id", "system", "path"):
            if not isinstance(clip.get(field), str) or not clip[field].strip():
                raise ValueError(f"a clip is missing {field}")
        if clip["id"] in seen:
            raise ValueError(f"two clips share the id {clip['id']}")
        seen.add(clip["id"])
        if not Path(clip["path"]).is_file():
            raise ValueError(f"the clip {clip['id']} is not at {clip['path']}")
    return clips


def rate(
    clips: list, rater: str, out_dir: Path, ask=input, show=print, blind=False, seed=None
) -> Path:
    if not rater.strip():
        raise ValueError("the rater needs a name")
    order = list(clips)
    if blind:
        random.Random(seed).shuffle(order)
    ratings = []
    for index, clip in enumerate(order, start=1):
        if blind:
            show(f"[{index}/{len(order)}]")
        else:
            show(f"[{index}/{len(order)}] {clip['system']} {clip['id']}: {clip['path']}")
        if clip.get("text"):
            show(f"  {clip['text']}")
        while True:
            answer = ask("  rate 1 to 5: ").strip()
            if answer.isdigit() and int(answer) in SCORES:
                break
            show("  a rating is a whole number from 1 to 5")
        ratings.append(
            {
                "clip": clip["id"],
                "system": clip["system"],
                "score": int(answer),
                "path": clip["path"],
            }
        )
    target = out_dir / f"{rater.strip().lower().replace(' ', '-')}.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    payload = {
        "rater": rater.strip(),
        "rated_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "blind": bool(blind),
        "ratings": ratings,
    }
    target.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    return target


def read_ratings(directory: Path) -> dict:
    collected = {}
    for path in sorted(Path(directory).glob("*.json")):
        payload = json.loads(path.read_text(encoding="utf-8"))
        for rating in payload.get("ratings", []):
            score = rating.get("score")
            system = rating.get("system")
            if not isinstance(score, int) or score not in SCORES:
                raise ValueError(f"{path.name} carries an invalid score for {rating.get('clip')}")
            if not isinstance(system, str) or not system.strip():
                raise ValueError(f"{path.name} carries a rating with no system")
            collected.setdefault(system.strip(), []).append(score)
    return collected


def render(collected: dict) -> tuple:
    lines = []
    short = []
    for system, values in sorted(collected.items()):
        mean, half = interval(values)
        if len(values) < MIN_RATINGS:
            short.append(f"{system} has {len(values)} ratings and needs {MIN_RATINGS}")
            continue
        lines.append(
            f"{system}: mean {mean:.2f} over {len(values)} ratings, "
            f"95 percent interval {mean - half:.2f} to {mean + half:.2f}"
        )
    return lines, short


def parse(argv: list) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Listening panel and MOS proxy.")
    commands = parser.add_subparsers(dest="command", required=True)
    collect = commands.add_parser("rate", help="collect one rater's scores")
    collect.add_argument("--sheet", required=True)
    collect.add_argument("--rater", required=True)
    collect.add_argument("--out", default="out/panel")
    collect.add_argument("--blind", action="store_true", help="hide the system and shuffle the clips")
    collect.add_argument("--seed", type=int, default=None, help="order seed for a blind session")
    report = commands.add_parser("report", help="summarise every rating collected so far")
    report.add_argument("--ratings", default="out/panel")
    return parser.parse_args(argv)


def main(argv: list) -> int:
    args = parse(argv)
    if args.command == "rate":
        try:
            clips = load_sheet(Path(args.sheet))
            target = rate(clips, args.rater, Path(args.out), blind=args.blind, seed=args.seed)
        except (ValueError, OSError) as error:
            print(f"panel: {error}", file=sys.stderr)
            return 1
        print(f"written to {target}")
        return 0
    try:
        collected = read_ratings(Path(args.ratings))
    except (ValueError, OSError) as error:
        print(f"panel: {error}", file=sys.stderr)
        return 1
    lines, short = render(collected)
    for line in lines:
        print(line)
    for line in short:
        print(f"not reported: {line}", file=sys.stderr)
    if not lines:
        print("panel: no system has enough ratings for a MOS proxy", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
