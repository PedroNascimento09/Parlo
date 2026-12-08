import argparse
import csv
import statistics
from pathlib import Path

RATING_COLUMNS = ["rater", "clip", "language", "system", "score"]
WER_COLUMNS = ["clip", "language", "system", "wer"]
SYSTEMS = ["base", "tune", "reference"]


def read_rows(path, columns):
    with path.open(encoding="utf-8", newline="") as handle:
        reader = csv.DictReader(handle)
        missing = [column for column in columns if column not in (reader.fieldnames or [])]
        if missing:
            raise ValueError(f"{path} has no column {', '.join(missing)}")
        return list(reader)


def ratings_by_language(rows):
    table = {}
    for row in rows:
        score = float(row["score"])
        if not 1 <= score <= 5:
            raise ValueError(f"{row['clip']} has a score outside 1 to 5: {row['score']}")
        key = (row["language"], row["system"])
        table.setdefault(key, []).append(score)
    return table


def wer_by_language(rows):
    table = {}
    for row in rows:
        value = float(row["wer"])
        if not 0 <= value <= 1:
            raise ValueError(f"{row['clip']} has a wer outside 0 and 1: {row['wer']}")
        table.setdefault((row["language"], row["system"]), []).append(value)
    return table


def report(ratings, wer, languages):
    lines = []
    for language in languages:
        lines.append(language)
        for system in SYSTEMS:
            scores = ratings.get((language, system), [])
            errors = wer.get((language, system), [])
            said = (
                f"{len(scores)} ratings, median {statistics.median(scores):.1f}, "
                f"mean {statistics.mean(scores):.2f}"
                if scores
                else "not measured"
            )
            heard = (
                f"wer {statistics.mean(errors):.3f} over {len(errors)} clips"
                if errors
                else "wer not measured"
            )
            lines.append(f"  {system}: {said}; {heard}")
    return lines


def main():
    parser = argparse.ArgumentParser(description="Per-language results for Parlo v1")
    parser.add_argument("--ratings", type=Path, required=True)
    parser.add_argument("--wer", type=Path, required=True)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    if args.dry_run:
        print("dry run: ratings file needs " + ", ".join(RATING_COLUMNS))
        print("dry run: wer file needs " + ", ".join(WER_COLUMNS))
        print("dry run: one line per language, no overall score")
        return
    try:
        ratings = ratings_by_language(read_rows(args.ratings, RATING_COLUMNS))
        wer = wer_by_language(read_rows(args.wer, WER_COLUMNS))
    except (OSError, ValueError, csv.Error) as error:
        raise SystemExit(f"evaluate: {error}")
    languages = sorted({language for language, _ in ratings})
    if not languages:
        raise SystemExit("evaluate: no rating to report")
    for line in report(ratings, wer, languages):
        print(line)


if __name__ == "__main__":
    main()
