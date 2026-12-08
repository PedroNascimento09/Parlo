import argparse
import json
from pathlib import Path

SPEC = {
    "base": "k2-fsa/OmniVoice",
    "target": "decoder",
    "rank": 16,
    "alpha": 32,
    "dropout": 0.05,
    "learning_rate": 1e-4,
    "warmup_ratio": 0.03,
    "epochs": 3,
    "batch_clips": 32,
    "seed": 20261208,
}


def load(manifest):
    entries = []
    with manifest.open(encoding="utf-8") as handle:
        for line in handle:
            line = line.strip()
            if not line:
                continue
            entries.append(json.loads(line))
    if not entries:
        raise ValueError(f"{manifest} is empty")
    return entries


def balance(entries, minimum):
    counts = {}
    for entry in entries:
        counts[entry["language"]] = counts.get(entry["language"], 0) + 1
    thin = sorted(language for language, count in counts.items() if count < minimum)
    if thin:
        raise ValueError(
            f"fewer than {minimum} clips for {', '.join(thin)}; "
            "a language with too few clips is dropped, not averaged in"
        )
    cap = min(counts.values())
    return counts, cap


def spec_for(entries, minimum, out):
    counts, cap = balance(entries, minimum)
    picked = []
    used = {}
    for entry in entries:
        language = entry["language"]
        used.setdefault(language, 0)
        if used[language] >= cap:
            continue
        used[language] += 1
        picked.append(entry["id"])
    spec = dict(SPEC)
    spec["languages"] = sorted(counts)
    spec["clips_per_language"] = cap
    spec["clips"] = len(picked)
    spec["out"] = out.as_posix()
    return spec, sorted(counts.items()), picked


def main():
    parser = argparse.ArgumentParser(description="Resolve the Parlo v1 LoRA run")
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--min-clips", type=int, default=8)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    try:
        entries = load(args.manifest)
        spec, counts, picked = spec_for(entries, args.min_clips, args.out)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        raise SystemExit(f"train_lora: {error}")
    for language, count in counts:
        print(f"{language}: {count} clips")
    print(
        f"balanced subset: {spec['clips']} clips, "
        f"{spec['clips_per_language']} per language, "
        f"{len(spec['languages'])} languages"
    )
    print(
        f"lora on the {spec['target']}, base frozen, rank {spec['rank']}, "
        f"alpha {spec['alpha']}, learning rate {spec['learning_rate']}"
    )
    if args.dry_run:
        print(f"dry run: would write the run specification to {args.out}/spec.json")
        print(f"dry run: {len(picked)} clips selected")
        return
    args.out.mkdir(parents=True, exist_ok=True)
    target = args.out / "spec.json"
    target.write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")
    (args.out / "clips.txt").write_text("\n".join(picked) + "\n", encoding="utf-8")
    print(f"wrote {target}; run the trainer in the OmniVoice checkout with this file")


if __name__ == "__main__":
    main()
