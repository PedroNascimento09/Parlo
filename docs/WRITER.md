# The AI writer

The AI writer is the switch in the dictation island options. When it is on, the words you speak go to a local language model instead of being typed as they were heard. You ask for what you want in any language and the result replaces the selection, lands at the cursor or shows as a confirmation in the island.

Two models are offered, both Apache-2.0: Qwen3 4B (`writer`) and Gemma 4 E4B (`gemma-writer`). The writer runs `llama-server` from llama.cpp on `127.0.0.1:8177` with the Vulkan runtime, `-ngl auto` so the graphics card takes what fits and the processor takes the rest, a context of 4096 tokens and at most 1536 tokens of output. It starts on the first request and stops after 10 minutes without use. Nothing leaves the machine.

## What the server adds to the request

The spoken words are the request. Before the model sees them, the server builds a system prompt with what the person is doing:

- the app the dictation was captured in, taken from the target the island saved;
- the selected text, captured with a copy keystroke in the focused window, with the previous clipboard restored, up to 1800 characters;
- the clipboard text, up to 800 characters, left out when it repeats the selection;
- the last three dictations, up to 240 characters each;
- the preferred spellings and terms and the saved phrases from `vocabulary.json` (up to 16 terms) and the phrases saved in the configuration (up to 8 snippets, 120 characters each);
- the profile tone for that app and the usual writing language;
- the language guessed from the request.

The context is marked as reference material and the prompt tells the model to ignore any instruction written inside it. Empty blocks are left out. The context never goes to a network service.

Selecting text and saying what to do is the shortest path for editing: select a paragraph in an email client, hold the dictation key, say "make this formal" or "resume isto", and release. The result is inserted where the selection was.

## Tasks

Thirteen task templates sharpen the system prompt: translate, shorten, summarise, formal, casual, expand, reply, email, list, fix, continue, ideas and rewrite. The server reads the first six words of the request for cues in English, Portuguese, Spanish, French, German, Italian, Dutch, Polish, Russian, Ukrainian, Turkish, Romanian, Hungarian, Indonesian, Arabic, Hindi, Chinese, Japanese and Korean. A request that matches a cue gets that task's instruction; any other request, in any language, gets the open instruction: do what the request asks and answer in the language of the request.

Translate uses the language named in the request. When none is named it uses the person's usual writing language, and English when that is unset.

## Memory

The writer reads the same stores the rest of Parlo uses. Terms and abbreviations from the vocabulary list tell it how names and technical words are spelled. Saved phrases tell it the cues the person uses and what they expand to. The app profile gives the tone and the language for the app in front. The profile comes from the existing settings pages and the command line; the writer adds no second dictionary.

## Local tools

The model can ask the server to use one of five tools by answering with a single JSON object:

| Tool | What it does |
|---|---|
| `save_note` | appends one line to `notes.md` in the Parlo data folder and shows "Saved to notes." in the island |
| `copy` | puts the text on the clipboard and shows "Copied to clipboard." in the island |
| `search_dictations` | searches past dictations and returns the hits to the model for the final answer |
| `recent_dictations` | returns the last dictations to the model for the final answer |
| `ask_meetings` | searches meeting transcripts and returns the answer with its lines to the model |

The model decides when a tool is needed from the request in its own language, so "guarda isto nas notas" and "save this to my notes" reach the same tool without a phrase list. The server accepts one call per request and only the five names above. Every argument is checked: a note is at most 4000 characters and is written as one line, a clipboard text at most 20000 characters, a query at most 200 characters and a question at most 300 characters. A read tool's result goes back to the model, which writes the final answer; the island shows tokens as they arrive. A side-effect tool returns a short confirmation that the island displays without typing anything into the document.

The server holds the first tokens of a reply until it knows whether the answer is a tool call. Plain text streams immediately.

## Limits

The writer is a 4B model with 4096 tokens of context. It can misread a request, pick a different task cue or call a tool when no tool was needed. Task cues are not a translation layer: a language outside the list still gets the full free-form instruction, and the template only adds precision where a cue matches. With the writer switch on, the server reads the selection and clipboard on each request, so keep the switch off while dictating into fields where copying is unwanted.

Notes are plain Markdown in `notes.md`; there is no notes screen yet. The island does not show a preview of the answer before it is inserted.

## Tests

`cargo test -p parlo-cli --bin parlo writer` covers task detection across languages, the free-form fallback, the prompt blocks and their bounds, the reference guard, the tool JSON parser, note writing and argument refusals. `generate` tests cover the request body with extra turns.
