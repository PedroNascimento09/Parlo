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

## 16 December 2026 — daily translation flow

Five additions make Translation a daily page. They keep the same privacy
rule: local engines send nothing, online engines need the consent switch, and
keys never come back to the page.

- Streaming: `POST /translate/stream` returns NDJSON lines, one row per
  paragraph or long-text segment. Each row carries the text translated so
  far, the progress count and the language pair; the last row carries the
  saved history entry. The engine still returns a whole paragraph at a time,
  so the page shows each finished paragraph while the next one is translating.
  The route accepts up to 20,000 characters and records one history entry for
  the whole document.
- Fixed terms: a glossary per language pair is stored in
  `translation_glossary.json` and edited on the Translation page
  (`POST /translate/glossary`). Before a chunk goes to the engine each term is
  replaced by an alphanumeric token, and the token is replaced by the fixed
  translation afterwards, with a whole-word fallback. Term matches ignore case
  and respect word boundaries; the longest term wins. This is deterministic
  and works with every engine, including engines that take no glossary
  parameter. Limits: 200 terms per pair, 80 characters per term, 120 per fixed
  translation.
- History: `translations.json` keeps the newest 500 entries with language
  pair, engine, original text, translation and favorite flag. The page can
  search, show favorites only, copy, repeat a translation in its original
  direction, remove one entry or clear all. `POST /translate/history` carries
  `favorite`, `remove` and `clear`; meeting-chunk translations ask not to be
  remembered so they do not fill the history.
- Long text and documents: the page has Short text and Long text or document
  modes. Long text uses the streaming route, keeps paragraphs separated and
  offers Copy, Download .txt and Download .md. A paragraph longer than 1,500
  characters is split at sentence or word boundaries.
- Fast flow: the pair is chosen on the Translation page itself and stored in
  `translation_direction.json`, with a one-click swap and a swap also available
  through `POST /translate/engines`. The shortcut `Ctrl+Alt+T`
  (`translate_shortcut` in `config.json`, editable in Settings) copies the
  selected text from the active program, stores it in memory, opens
  Translation and translates it automatically. The page consumes that pending
  text once; it is never written to disk. Copying the selection uses the same
  clipboard as the rest of Parlo, and the selected text is read back only when
  the shortcut runs.

## 16 December 2026 — everyday polish

- Long text mode loads `.txt`, `.md` and `.markdown` files from a visible file field or by dropping one on the text box. Files are checked for empty text, type and the 20,000 character limit before they fill the box. Loading a file switches to long text mode. The Clear button empties the box, the file name and the result.
- Translate and Translate document can be cancelled while they run. A cancelled stream adds no history entry and keeps the original text.
- `Ctrl+Enter` or `Cmd+Enter` in the text box translates. The result shows the engine that produced it. Errors use an alert region and point to Models when the fix is a model download or terms, or to the keys and address fields below.
- MyMemory short-mode translations longer than 400 characters are split into sentence or word groups on the server, the same way long mode already did. The history entry keeps the whole text.
- A global shortcut pressed while Translation is already open now asks the page to take the pending text through `window.parloTranslatePending`, so a second selection does not wait for a reload.
- History rows show when the translation was made, and exports use the loaded file name when one exists.

## 16 December 2026 — listen to the translation

- A finished translation has a Listen button beside Copy. It reads the translated text in the target language through the local voice endpoint, so the translated text never leaves this computer. The request sends the translated text, the chosen voice and the target language tag.
- The voice comes from the installed catalogue for that target language: the catalogue's best voice first, then the last voice picked in the app, then the active engine, then any installed voice that reads the language. When two voices are possible, the target language wins over the language in Settings.
- Without an installed voice for that language, the result says so in place and offers Open Models. A failed read also stays in the result with the reason and a way to open Models or Voices. The button is disabled while the voice is being made.
- The button is a normal button, so it works from the keyboard. It is shown only when the translation is complete. Long texts are read in one local request; the 20,000 character document limit already fits inside the 32,000 character speech limit.

## 16 December 2026 — counter, history listen, history export

- The composer shows how many characters the current mode holds (2,000 for Short text, 20,000 for Long text or document). When the text is near the limit or over it, the count says so and turns red. Switching to Short text with a longer text keeps the text in the box and shows that it is too long for that mode.
- Each row in History has a Listen button. It reads the saved translation with the same local voice path and target language as the result Listen button, and reports the voice, a missing voice or a failure inside that row. It does not call the translation engine again and does not change the active result.
- The History section has a Download .md button. It writes all saved history entries to `translation-history.md` with the language pair, favourite mark, date, engine, original and translation. The file is built in the page from history already on this computer; no new request is made.
- These changes add no CSS. They reuse the existing panel, notice, button and field-hint styles.

## Next, in this order

1. Measure one paragraph per online engine, with its conditions, and publish
   only what was run here.
