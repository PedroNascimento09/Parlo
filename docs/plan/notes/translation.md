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
| Amazon Translate | Online, key | `PARLO_CASCADE_MT=amazon`, key `access:secret`, region from `PARLO_AWS_REGION` (default `eu-west-1`). SigV4 is signed here. |
| Google Translate | Online, free | `PARLO_CASCADE_MT=google-free`, no key. It uses the free endpoint, for which Google publishes no terms. |
| DeepL | Online, key | `PARLO_CASCADE_MT=deepl`, key `PARLO_MT_KEY`. |
| Microsoft Translator | Online, key | `PARLO_CASCADE_MT=microsoft`, subscription key in `PARLO_MT_KEY`. |
| Google Cloud Translation | Online, key | `PARLO_CASCADE_MT=google-cloud`, API key in `PARLO_MT_KEY`. |
| MyMemory | Online, no key | `PARLO_CASCADE_MT=mymemory`. |
| LLM, OpenAI-compatible | Online, key | `PARLO_CASCADE_MT=llm`, key in `PARLO_MT_KEY`, address in `PARLO_LLM_URL`, model in `PARLO_LLM_MODEL`; it asks for the translation only. |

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

## Measured live

On 10 December 2026, from this machine, on the sentence "Bom dia, o comboio
parte às oito.": MyMemory answered "Good morning. The train leaves at eight."
and the free Google endpoint answered "Good morning, the train leaves at
eight." Both runs took under the twenty second timeout. Nothing else was
called: DeepL, Google Cloud, Microsoft, Amazon and the language model refuse
until a key exists, and no key exists here.

## Limits

- The Translation page lists all nine engines with their state, the action
  that fits each one, the key field and the sentence about text leaving the
  computer. `GET /translate` and `POST /translate` carry the same state to any
  client, and `parlo serve` hands the saved key to the engine as
  `PARLO_MT_KEY`.
- All nine rows exist now and every one answers from this build. Two of them
  were run for real here; the keyed ones were checked only against a local
  server that speaks their protocol.
- The keys are not measured. A number for a provider would describe its
  servers on one day, not this build, so none is published.
- Amazon needs the access key and the secret together, written as
  `access:secret` in the one key field.
- The local path still carries every measured claim. The provider path adds a
  choice, not a better translation.

## Keys, one per provider

One saved key used to serve every provider, so saving a Google key erased the
DeepL one and the next user picked the wrong engine and got a refusal. Better
than the reference, which keeps one field per provider on its own page without
saying they changed together: Parlo keeps one card per keyed provider inside
the Online section of the Translation page, and the cards change together
with one save.

- Keys live in `translation_keys` in `config.json`, one entry per engine id
  (`google-cloud`, `deepl`, `microsoft`, `amazon`, `llm`), never shown back
  after the save, and handed to the engine as `PARLO_MT_KEY` only for the
  engine that is picked and switched on.
- A pre-existing single `translation_key` is the picked engine's key until
  the map has an entry for it, so old saves keep translation working.
- Amazon carries one extra field, the region, saved in
  `translation_regions`, honored as `PARLO_AWS_REGION` and defaulting to
  `eu-west-1`. There is no profile field because the SigV4 signer here needs
  the access key and secret together, written as `access:secret`.
- DeepL free versus paid is still the key's `:fx` suffix, and a base URL
  override stays an environment variable (`PARLO_MT_URL`), not a user field,
  because no typed URL is ever used by default anywhere.
- Microsoft carries no region field: Parlo's Microsoft endpoint is global and
  asks only for the subscription key.
- Test buttons stay with their engine rows: a key card never invents a second
  test, and the inline key input in the engine row is gone because it shared
  the one placeholder (`DeepL key`) for every provider.

## 10 December 2026, evening — address, model, test

- The language model row now carries its address and model in the app
  (`translation_url`, `translation_model`), saved through `POST /translate`
  and handed to the engine as `PARLO_LLM_URL` / `PARLO_LLM_MODEL`. The two
  environment variables still win when set by hand.
- A plain-HTTP language model address is accepted only on this computer or a
  private address; a public host without encryption is refused with a
  sentence. Two tests pin both halves of that rule.
- Every online row carries a Test button. The probe translates one sentence
  with the saved key and answers with the translation, or with the same
  refusal a translation would give. New op `translate_text` on the sidecar,
  restore of the environment after the call, two tests. Live check: MyMemory
  answered "Good morning, the train leaves at eight." and Google free
  answered the same.

## Next, in this order

1. Measure one paragraph per online engine, with its conditions, and publish
   only what was run here.
