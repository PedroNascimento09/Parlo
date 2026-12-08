import contextlib
import json
import sys
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "out" / "voice-sheet"
sys.path.insert(0, str(ROOT / "engines" / "tts-pocket"))

from spoken import expand
OUT.mkdir(parents=True, exist_ok=True)

VOICES = [
    ("Parlo Rafael", "rafael"),
    ("Parlo Anna", "anna"),
    ("Parlo Azelma", "azelma"),
    ("Parlo Bill", "bill_boerst"),
    ("Parlo Caro", "caro_davy"),
    ("Parlo Charles", "charles"),
    ("Parlo Cosette", "cosette"),
    ("Parlo Eponine", "eponine"),
    ("Parlo Eve", "eve"),
    ("Parlo Fantine", "fantine"),
    ("Parlo George", "george"),
    ("Parlo Javert", "javert"),
    ("Parlo Jean", "jean"),
    ("Parlo Marius", "marius"),
    ("Parlo Mary", "mary"),
    ("Parlo Michael", "michael"),
    ("Parlo Paul", "paul"),
    ("Parlo Peter", "peter_yearsley"),
    ("Parlo Stuart", "stuart_bell"),
    ("Parlo Vera", "vera"),
]

SENTENCES = [
    "Hoje está um dia bonito em Lisboa e apetece passear à beira do rio.",
    "O comboio parte às oito e meia e custa 12 euros e 50 cêntimos.",
]


def main() -> int:
    print("loading the Portuguese model", flush=True)
    with contextlib.redirect_stdout(sys.stderr):
        from pocket_tts import TTSModel

        model = TTSModel.load_model(language="portuguese")
    files = []
    for label, speaker in VOICES:
        state = model.get_state_for_audio_prompt(speaker)
        for index, sentence in enumerate(SENTENCES, start=1):
            with contextlib.redirect_stdout(sys.stderr):
                audio = model.generate_audio(state, expand(sentence, "pt"))
            samples = audio.detach().cpu().numpy().squeeze()
            pcm16 = (samples.clip(-1.0, 1.0) * 32767).astype("<i2").tobytes()
            name = f"{speaker}-{index}.wav"
            with wave.open(str(OUT / name), "wb") as handle:
                handle.setnchannels(1)
                handle.setsampwidth(2)
                handle.setframerate(24000)
                handle.writeframes(pcm16)
            files.append(name)
            print(f"{label} sentence {index}: {len(samples) / 24000:.2f} s", flush=True)
    rows = []
    for label, speaker in VOICES:
        playable = []
        for index, sentence in enumerate(SENTENCES, start=1):
            clip = f"{speaker}-{index}"
            ratings = "".join(
                f'<label><input type="radio" name="{clip}" value="{value}"> {value}</label>'
                for value in range(1, 6)
            )
            playable.append(
                f'<div class="clip" data-voice="{speaker}" data-label="{label}">'
                f"<p>&ldquo;{sentence}&rdquo;</p>"
                f'<audio controls src="{clip}.wav"></audio>'
                f'<div class="rate">{ratings}</div></div>'
            )
        rows.append(f'<tr><td class="voice">{label}</td><td>{"".join(playable)}</td></tr>')
    page = f"""<!doctype html>
<html lang="pt"><head><meta charset="utf-8"><title>Voice sheet</title>
<style>
body {{ font-family: system-ui, sans-serif; max-width: 960px; margin: 2em auto; padding: 0 1em; color: #111; }}
table {{ border-collapse: collapse; width: 100%; }}
th, td {{ border-bottom: 1px solid #ddd; padding: .6em .4em; vertical-align: top; text-align: left; }}
.voice {{ font-weight: 600; white-space: nowrap; }}
.clip {{ margin-bottom: .4em; }}
.clip p {{ margin: .1em 0; font-size: .9em; color: #444; }}
audio {{ width: 220px; }}
.rate label {{ margin-right: .5em; }}
.note {{ background: #f6f6f2; padding: 1em; border-radius: 8px; }}
button {{ margin-top: 1em; padding: .5em 1em; }}
</style></head><body>
<h1>Voice sheet — Portuguese, Pocket TTS</h1>
<p class="note">Rate every sample from 1 (robotic) to 5 (sounds like a person). The button downloads a JSON file that
<code>parlo eval --run</code> turns into a mean score with its interval: the ratings of a voice are its samples, from however many people filled the sheet. A voice needs at least five ratings before that score exists, so with two samples per voice three people are enough. Nothing here is a claim: until somebody rates these, the naturalness of every voice is unmeasured.</p>
<table><tr><th>Voice</th><th>Samples and ratings</th></tr>
{"".join(rows)}
</table>
<button id="export">Download ratings JSON</button>
<script>
document.getElementById('export').onclick = () => {{
  const voices = new Map();
  document.querySelectorAll('.clip').forEach(clip => {{
    const picked = clip.querySelector('input:checked');
    if (!picked) return;
    const key = 'pocket-' + clip.dataset.voice;
    if (!voices.has(key)) voices.set(key, {{ id: key, label: clip.dataset.label, ratings: [] }});
    voices.get(key).ratings.push(Number(picked.value));
  }});
  const synthesisers = [...voices.values()];
  const blob = new Blob([JSON.stringify({{ synthesisers }}, null, 2)], {{ type: 'application/json' }});
  const link = document.createElement('a');
  link.href = URL.createObjectURL(blob);
  link.download = 'voice-ratings.json';
  link.click();
}};
</script>
</body></html>
"""
    (OUT / "index.html").write_text(page, encoding="utf-8")
    (OUT / "manifest.json").write_text(
        json.dumps({"sentences": SENTENCES, "files": files}, indent=2), encoding="utf-8"
    )
    print(f"wrote {OUT / 'index.html'} and {len(files)} wav files")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
