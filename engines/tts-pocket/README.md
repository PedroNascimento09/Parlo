# Pocket TTS, the narrating voice

Pocket TTS is Kyutai's 100 million parameter speech model: MIT for the Python
package, Apache-2.0 for the Rust backend, CC-BY-4.0 for the weights, and small
enough to read aloud on a processor. Seven languages ship with it, Portuguese
among them.

The bridge is `say.py`: one process, one request, one JSON line back. The Rust
side owns the file handling and the measurement, in
`crates/parlo-cli/src/narration.rs`.

The reading side is `serve.py`: the persistent JSON lines sidecar the speech
pool starts for read aloud, one process per machine with one model per
language loaded on first use, so the load is paid once and not per sentence.
It declines a pace other than 1.0 by name, because the model has none.

```bash
python -m pip install -r engines/tts-pocket/requirements.txt
parlo voice say "Hoje está um dia bonito em Lisboa." --language pt
parlo voice say --script notes.txt --out narration.wav
parlo voice say "Bom dia." --profile Ana
```

The first run of a language downloads its weights, which is why the load time on
the first run is much longer than on the second.

## Voices

The catalogue voices are precomputed states, so conditioning one costs almost
nothing once the model is loaded. The default per language is `rafael` for
Portuguese, `estelle` for French, `giovanni` for Italian, `lola` for Spanish,
`juergen` for German, `daan` for Dutch and `alba` for English; `--voice` takes
any name from the catalogue that `say.py` prints when the name is wrong.

## Limits

- English, Portuguese, French, German, Spanish, Italian and Dutch. A language
  without a model is refused with the list of the ones that have one.
- No speed control: the text is read at the model's pace.
- Voice cloning is not wired up yet. Its weights sit behind an automatic gate
  on `huggingface.co/kyutai/pocket-tts`, which one free account accepts with a
  click; Parlo holds no account and no token for it, and every other file is
  read from `resolve/main` over HTTPS with the published digest and no login.
  `say.py` refuses a reference rather than pretending, and a profile only
  chooses the language for now.
- A profile's wave is never sent anywhere: the model runs on this machine and
  the text lives in a temporary file that is removed as soon as the bridge has
  read it.
