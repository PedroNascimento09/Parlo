# Fine-tuning Parlo v1

Parlo v1 is a fine-tune of OmniVoice, not a new model. OmniVoice covers the
languages, and that number is OmniVoice's: Parlo adds none of them. What the
fine-tune is for is narrower:

- the voice stays the same person when the language changes;
- prosody does not collapse in languages with less training data;
- pauses and sentence transitions sound spoken rather than cut.

It is not for accents, and it is not how a language is taught to the model. A
language OmniVoice cannot speak is still missing after this fine-tune.

## Order of work

The cheap steps come first, and each one is measured before the next begins. If
the base already reaches the target after them, the LoRA is the last ten per
cent and does not happen at all.

1. **Reference audio.** One clean clip of 10 to 30 seconds: mono, 24 kHz, no
   music, no room echo, one speaker, no clipping. This is the voice the tune
   keeps across languages, so a noisy reference is copied into every language.
2. **Sentence chunking.** Split on sentence boundaries, not on a character
   count; `prepare.py` refuses a clip over `--max-seconds` (30 by default) instead
   of training on a paragraph read in one breath. A chunk that ends mid-clause teaches the model to end mid-clause, and
   no amount of training repairs a bad split.
3. **Inference knobs.** Temperature, top-p and the noise scale are tuned against
   the blind test before any weight changes. This costs one afternoon and a GPU
   is not required for the rating, only for the samples.
4. **LoRA.** Only when the three above are exhausted. Decoder only, base frozen,
   balanced subset of languages.

## Data

Every clip needs three things before it enters the manifest:

- a licence compatible with a non-commercial derivative of CC-BY-NC-4.0;
- a listed source (URL, corpus name and version);
- one speaker whose reference clip is the same person as the training clips.

`engines/finetune/prepare.py` refuses a clip without a licence, so unknown
provenance cannot enter by accident. Recorded volunteers need written consent
for a non-commercial model; a corpus under a research-only licence is not
compatible with redistribution even when the tune stays private, so it is
excluded.

The subset is balanced by language, not by hours: the same number of clips per
language, capped by the smallest language, so a language with a large corpus
does not drown the others. The exact list and counts are recorded in the
manifest, which is the file the evaluation reads.

## LoRA

LoRA on the decoder, base frozen, on the balanced subset.

| Setting | Starting point |
|---|---|
| Rank | 16 |
| Alpha | 32 |
| Dropout | 0.05 |
| Learning rate | 1e-4 |
| Warm-up | 3 per cent of steps |
| Epochs | 3, early stop on held-out loss per language |
| Target modules | decoder self-attention and feed-forward projections |
| Batch | largest that fits, gradient accumulation to 32 clips |

These are a starting point to be tuned, not a measured optimum: no run of them
has been completed here. The run happens in the OmniVoice checkout, which stays
outside this repository, because that tree owns the model code and the licence
chain. `train_lora.py` writes and validates the run specification; it does not
carry a second copy of the trainer.

## Evaluation

The blind test is the only thing that may put "sounds human" in a document.

- 20 clips, fixed and stored in `engines/finetune/eval/clips.json`.
- Each clip is heard by 8 to 10 people who do not know which system made it.
- One question, 1 to 5: does this sound like a person or a robot.
- Systems: the base, the tune, and a commercial reference when one is licensed
  for the comparison.
- Per language, never one average across languages. A mean hides the language
  that got worse, and that language is the reason the tune exists.
- WER round trip (synthesised audio into the recogniser) as the cheap number
  beside the rating.

`evaluate.py` computes per-language results and prints `not measured` for a
language with no ratings. It refuses to print a single overall score.

## Publishing a checkpoint

The tune inherits CC-BY-NC-4.0 from OmniVoice, which has no share-alike clause,
so publishing the weights is not required. Parlo publishes:

- this recipe and the scripts that produce the manifest and the run spec;
- the evaluation protocol, the clips and the ratings once they exist;
- the source and licence of every training clip.

The checkpoint itself stays private. The engine, the download and the app stay
non-commercial for as long as it is in the build, which is the rule already in
[`docs/MODEL_LICENSES.md`](MODEL_LICENSES.md).

## What is measured

| Item | State |
|---|---|
| Normalisation of numbers, dates, money and units per locale | Unit tested in `crates/parlo-cli/src/textnorm.rs`; four locales have a table |
| Voice identity across languages | Not measured |
| Prosody in low-resource languages | Not measured |
| Pauses and transitions | Not measured |
| WER round trip | Not measured |
| Preference against the base | Not measured |
| Preference against a commercial reference | Not measured |

This table is the honest state of the engine. The registry row says
`Alpha` until the rows above have numbers, and `docs/ENGINES.md` repeats the
same split.

## Scripts

```bash
py -3 engines/finetune/prepare.py --clips data/clips --licence CC-BY-4.0 \
    --source "Corpus name, version, URL" --out data/manifest.jsonl --dry-run
py -3 engines/finetune/train_lora.py --manifest data/manifest.jsonl \
    --out outputs/parlo-v1 --dry-run
py -3 engines/finetune/evaluate.py --ratings data/ratings.csv \
    --wer data/wer.csv --dry-run
```

Each script runs with `--dry-run`, prints what it would do and writes nothing.
The tests run with:

```bash
py -3 -m unittest discover -s engines/finetune -p "test_*.py"
```
