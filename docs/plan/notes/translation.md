# Translation

The reference (VoiceStudio 0.5.8) shows nine translators on one page. Each row
says whether the engine is local or online and shows what to do next: a local
engine that has no weights offers a download, an online engine without a key
offers the key field, and a configured one says it is ready. Its Privacy page
keeps the translator offline by default. This note records what Parlo has, what
was added for this area, and what is still missing.

## The nine rows and where Parlo stands

| Reference engine | Kind | Parlo |
|---|---|---|
| Argos | Local, fast | OPUS-MT packs through CTranslate2. Measured PT↔EN; eleven more pairs marked experimental. |
| NLLB-200 | Local, heavy | `facebook/nllb-200-distilled-600M` through `transformers`, 24 languages, CC-BY-NC-4.0, accepted in the app before download. Measured PT→EN and EN→FR on one sentence each. |
| Amazon Translate | Online | Not implemented. |
| Google Translate | Online, free | Not implemented. |
| DeepL | Online, key | `parlo_cascade/remote_mt.py`, switched on with `PARLO_CASCADE_MT=deepl` and keyed with `PARLO_MT_KEY`. |
| Microsoft Translator | Online, key | Not implemented. |
| Google Cloud Translation | Online, key | Not implemented. |
| MyMemory | Online, no key | `parlo_cascade/remote_mt.py`, switched on with `PARLO_CASCADE_MT=mymemory`. |
| LLM, OpenAI-compatible | Online, key | Not implemented. The key and endpoint already exist for the Intelligence feature and can be reused. |

## What the remote translator does

`from_environment` in `engines/cascade/parlo_cascade/mt.py` asks
`remote_mt.from_environment` first when `PARLO_CASCADE_MT` names a provider. A
provider returns a callable that turns one text into one text, the same shape
the packs and NLLB already return, so nothing above the engine changes.

- DeepL posts JSON to `api-free.deepl.com` when the key ends in `:fx`, and to
  `api.deepl.com` otherwise. The key travels in `Authorization` and the pair in
  upper case, which is what its API expects.
- MyMemory asks with a query string, uses `pt-PT` for Portuguese, and refuses
  text longer than 500 characters before any request is sent.
- A refusal comes back as a sentence a person can act on: a key that was
  refused, a rate limit, an exhausted plan, a provider that cannot be reached,
  and an answer that carries no translation.
- Nothing uses a provider unless the user switched it on. A pair the provider
  does not list falls through to the local path instead of guessing.
- `PARLO_MT_URL` points both providers at another address. The tests use it to
  talk to a local server, so no test touches the network.

The text leaves the machine when a provider is on. That is the whole point of
an online engine, and the app has to say it before the key is saved.

## Limits

- The Translation page lists all nine engines with their state, the action
  that fits each one, the key field and the sentence about text leaving the
  computer. `GET /translate` and `POST /translate` carry the same state to any
  client, and `parlo serve` hands the saved key to the engine as
  `PARLO_MT_KEY`.
- Amazon, Google Translate, Google Cloud, Microsoft and the LLM row are not
  written. Each needs its own request shape and its own key field.
- No online provider is measured here. A number for DeepL or MyMemory would
  describe their servers on one day, not this build, so none is published.
- The local path still carries every measured claim. The provider path adds a
  choice, not a better translation.

## Next, in this order

1. The Translation list in the app: one row per engine, local or online, with
   the action that fits it and the sentence about text leaving the machine.
2. Keys in settings, stored like the Hugging Face token and never shown again.
3. Microsoft and Google Cloud, whose request shape is a key plus a region.
4. Amazon Translate and the LLM row, which can reuse the Intelligence endpoint.
