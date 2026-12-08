import argparse
import json
import wave
from pathlib import Path

REFERENCE_SECONDS = (10.0, 30.0)


def read_clip(wav):
    with wave.open(str(wav), "rb") as audio:
        frames = audio.getnframes()
        rate = audio.getframerate()
        channels = audio.getnchannels()
        width = audio.getsampwidth()
    if channels != 1:
        raise ValueError(f"{wav} has {channels} channels, needs mono")
    if rate != 24000:
        raise ValueError(f"{wav} is {rate} Hz, needs 24000")
    if width != 2:
        raise ValueError(f"{wav} is {width * 8} bit, needs 16 bit")
    seconds = frames / rate
    if seconds <= 0:
        raise ValueError(f"{wav} is empty")
    return seconds, rate


def clip_entry(wav, text, language, licence, source, max_seconds=30.0):
    if not licence.strip():
        raise ValueError(f"{wav} has no licence")
    if not source.strip():
        raise ValueError(f"{wav} has no source")
    words = text.read_text(encoding="utf-8").strip()
    if not words:
        raise ValueError(f"{wav} has an empty transcript")
    seconds, rate = read_clip(wav)
    if seconds > max_seconds:
        raise ValueError(
            f"{wav} is {seconds:.1f} s, over {max_seconds:.0f} s; "
            "cut it on a sentence boundary and add the parts"
        )
    return {
        "id": f"{language}/{wav.stem}",
        "audio": wav.as_posix(),
        "text": words,
        "language": language,
        "seconds": round(seconds, 3),
        "rate": rate,
        "licence": licence,
        "source": source,
    }


def build(clips, licence, source, languages, max_seconds=30.0):
    entries = []
    for language_dir in sorted(p for p in clips.iterdir() if p.is_dir()):
        language = language_dir.name
        if languages and language not in languages:
            continue
        for wav in sorted(language_dir.glob("*.wav")):
            text = wav.with_suffix(".txt")
            if not text.exists():
                raise ValueError(f"{wav} has no transcript beside it")
            entries.append(
                clip_entry(wav, text, language, licence, source, max_seconds)
            )
    if not entries:
        raise ValueError(f"{clips} has no clip to prepare")
    return entries


def summary(entries):
    languages = {}
    for entry in entries:
        languages.setdefault(entry["language"], []).append(entry)
    rows = []
    for language, items in sorted(languages.items()):
        seconds = sum(item["seconds"] for item in items)
        reference = [
            item["id"]
            for item in items
            if REFERENCE_SECONDS[0] <= item["seconds"] <= REFERENCE_SECONDS[1]
        ]
        rows.append(
            {
                "language": language,
                "clips": len(items),
                "seconds": round(seconds, 3),
                "reference_candidates": reference,
            }
        )
    return rows


def main():
    parser = argparse.ArgumentParser(description="Build the Parlo v1 manifest")
    parser.add_argument("--clips", type=Path, required=True)
    parser.add_argument("--licence", required=True)
    parser.add_argument("--source", required=True)
    parser.add_argument("--languages", default="")
    parser.add_argument("--max-seconds", type=float, default=30.0)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    languages = [item.strip() for item in args.languages.split(",") if item.strip()]
    try:
        entries = build(
            args.clips, args.licence, args.source, languages, args.max_seconds
        )
    except (OSError, ValueError, wave.Error) as error:
        raise SystemExit(f"prepare: {error}")
    rows = summary(entries)
    for row in rows:
        print(
            f"{row['language']}: {row['clips']} clips, {row['seconds']} s, "
            f"{len(row['reference_candidates'])} reference candidates"
        )
    thin = [row["language"] for row in rows if not row["reference_candidates"]]
    if thin:
        print(f"no reference clip of 10 to 30 s for: {', '.join(thin)}")
    if args.dry_run:
        print(f"dry run: would write {len(entries)} clips to {args.out}")
        return
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with args.out.open("w", encoding="utf-8") as handle:
        for entry in entries:
            handle.write(json.dumps(entry, ensure_ascii=False) + "\n")
    print(f"wrote {len(entries)} clips to {args.out}")


if __name__ == "__main__":
    main()
