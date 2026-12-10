# Hugging Face access

Most models in Parlo download without an account. A few are **gated**: their
publisher put them behind a click on the model page and a personal token. This
page shows how to unlock every one of them once, in the app and from a
terminal.

## What needs a token

| Model | Feature | Card to accept |
|---|---|---|
| pyannote 3.1 | Diarisation | [speaker-diarization-3.1](https://huggingface.co/pyannote/speaker-diarization-3.1) and [segmentation-3.0](https://huggingface.co/pyannote/segmentation-3.0) |
| CSM-1B | Read aloud | [sesame/csm-1b](https://huggingface.co/sesame/csm-1b) |
| Pocket TTS | Voice cloning | [kyutai/pocket-tts](https://huggingface.co/kyutai/pocket-tts) |

Everything else needs no token. Some models are **non commercial**, which is a
different gate: no account, no token, only an explicit acceptance in Parlo. The
row says which terms apply.

One token unlocks all of them. You do not need one token per model.

## Step 1: make an account

Open [huggingface.co/join](https://huggingface.co/join) and sign up. A free
account is enough. Confirm the email, because the token page only works on a
confirmed account.

## Step 2: accept each model card

Open the card for every gated model you want, read the terms and press the
button that grants access (usually named *Agree and access repository*). Do this
once per card in the table above:

- [pyannote/speaker-diarization-3.1](https://huggingface.co/pyannote/speaker-diarization-3.1)
- [pyannote/segmentation-3.0](https://huggingface.co/pyannote/segmentation-3.0)
- [sesame/csm-1b](https://huggingface.co/sesame/csm-1b)
- [kyutai/pocket-tts](https://huggingface.co/kyutai/pocket-tts), only if you use
  voice cloning

If you skip this step, the token is valid but the download is refused with
message `401` or `403`.

## Step 3: create a read token

1. Open [huggingface.co/settings/tokens](https://huggingface.co/settings/tokens).
2. Press **Create new token**.
3. Choose **Read** as the role. A write token is never needed here.
4. Name it `parlo` and press **Create token**.
5. Copy the value. It starts with `hf_` and it is shown once.

Keep the value private. Anyone who holds it can read your gated models.

## Step 4: save the token in Parlo

1. Open the app.
2. Go to **Settings** and then **Licences**.
3. Find the **Hugging Face** panel.
4. Paste the token in the field that shows `hf_…` and press **Save token**.
5. The line changes from `No token` to `Token saved`.

The field hides the value and the app only says whether a token is stored. It
never shows the token again.

Now open the model row and press **Download**. The model installs like any
other one, and the row shows `On disk` when the files are there.

For pyannote, install the Python package once in the same environment:

```
.venv\Scripts\python.exe -m pip install pyannote.audio
```

On macOS or Linux it is `.venv/bin/python -m pip install pyannote.audio`.

## What Parlo does with the token

- It is stored in your own `config.json`, in Parlo's data folder.
- It is handed to the downloader and to an engine that has to fetch gated
  weights, as `HF_TOKEN`. Nothing else receives it.
- It is never written to a log, a transcript or a request, and Parlo has no
  telemetry.
- The only servers that see it are `huggingface.co` and its download host.

## When it fails

| What you see | What it means | What to do |
|---|---|---|
| `the pyannote weights are gated: accept the terms at … and save a read token in Settings, Licences` | No token is saved. | Do steps 2 to 4. |
| `Hugging Face refused this token: accept the terms at …` | The token is valid but that account has not accepted the card. | Accept the card with the same account that owns the token. |
| `the CSM-1B weights are gated: accept the card at … and sign in` | The card was not accepted. | Accept it, then press Download again. |
| `401` or `403` from a download | The token was removed, expired or has the wrong account. | Create a new read token and save it again. |
| The download runs and then says the file does not match | The transfer stopped early. | Press Download again; it resumes where it stopped. |

A non commercial model refuses with `non commercial; accept its licence before
the download`. That message is not about Hugging Face. Open the row, read the
terms and accept them in Parlo.

## The same token from a terminal

```
set HF_TOKEN=hf_your_token_here
python engines/cascade/scripts/setup_models.py --only pyannote-3.1
```

On macOS or Linux use `export HF_TOKEN=hf_your_token_here` instead. To fetch
CSM-1B the installer also needs `pip install huggingface_hub`.

A shell variable is not saved by Parlo and Parlo's saved token is not exported
to your shell. Use one or the other.

## Removing the token

Press **Remove token** in the same panel. The value is deleted from
`config.json`. Models that are already installed keep working, because their
files are on this machine. Only the next gated download asks again.

## If a model page is not in the table

Open the model row in the library and read its note. Every gated row names the
card to accept and says that a token is needed. A model that names no card needs
no account at all.
