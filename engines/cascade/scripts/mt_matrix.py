import argparse
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent.parent
CORPUS = ROOT / "benchmarks" / "corpus" / "translation.jsonl"
SETUP = Path(__file__).resolve().parent / "setup_models.py"

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import mt_gate
from parlo_cascade import mt, packs


def pairs_from_setup():
    spec = importlib.util.spec_from_file_location("setup_models", SETUP)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return [(source, target) for _, source, target in module.PAIR_UNITS]


def rows_for(source, limit):
    rows = []
    for line in CORPUS.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        spoken = "pt" if row["source"].startswith("pt") else row["source"]
        if spoken == source:
            rows.append(row)
    return rows[:limit]


def structural(row, output, target):
    finished = dict(row)
    finished["target"] = target
    finished["reference"] = output
    return mt_gate.check(finished, output)


def save(results, out):
    if not out:
        return
    destination = Path(out)
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(
        json.dumps(results, indent=2, ensure_ascii=False), encoding="utf-8"
    )


def measure(pairs, limit, threads, out):
    available = {
        (entry.get("from_code"), entry.get("to_code"))
        for entry in packs.index_entries()
    }
    results = []
    for source, target in pairs:
        if (source, target) not in available:
            results.append(
                {
                    "pair": f"{source}->{target}",
                    "state": "no package in the index",
                }
            )
            continue
        rows = rows_for(source, limit)
        if not rows:
            results.append(
                {"pair": f"{source}->{target}", "state": f"no {source} sentences in the corpus"}
            )
            continue
        try:
            folder = packs.install(source, target)
            translator = mt.MarianTranslator(folder, threads=threads, language=target)
        except Exception as error:
            results.append(
                {"pair": f"{source}->{target}", "state": f"not installed: {error}"}
            )
            continue
        totals = {"numbers": 0, "clock": 0, "negation": 0, "names": 0, "complete": 0}
        failures = []
        for row in rows:
            try:
                output = translator(row["text"])
            except Exception as error:
                totals = None
                results.append(
                    {"pair": f"{source}->{target}", "state": f"failed on {row['id']}: {error}"}
                )
                break
            flags = structural(row, output, target)
            for key in totals:
                totals[key] += 1 if flags[key] else 0
            if not all(flags[key] for key in ("numbers", "negation", "names", "complete")):
                failures.append({"id": row["id"], "out": output})
        if totals is None:
            continue
        scored = {
            key: round(value / len(rows), 3) for key, value in totals.items()
        }
        state = "passes" if all(
            scored[key] >= mt_gate.THRESHOLDS[key] for key in mt_gate.THRESHOLDS
        ) else "below threshold"
        results.append(
            {
                "pair": f"{source}->{target}",
                "state": state,
                "rows": len(rows),
                "scores": scored,
                "sample_failures": failures[:3],
            }
        )
        print(f"{source}->{target} {state} {scored}", flush=True)
        save(results, out)
    return results


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument("--limit", type=int, default=12)
    parser.add_argument("--threads", type=int, default=4)
    parser.add_argument("--out", default="")
    parser.add_argument("--pair", default="", help="only this pair, as pt>es")
    args = parser.parse_args(argv)

    picked = pairs_from_setup()
    if args.pair:
        source, _, target = args.pair.partition(">")
        picked = [(source, target)]
    results = measure(picked, args.limit, args.threads, args.out)
    passing = [row for row in results if row.get("state") == "passes"]
    print(f"\n{len(passing)} of {len(results)} pairs pass the structural gate")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
