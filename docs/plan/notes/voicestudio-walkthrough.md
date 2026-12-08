# VoiceStudio, page by page: what it does and what Parlo could borrow

Second pass, deeper than the first. A running copy was walked in a browser:
every workspace, every settings page and every model-type page, reading the
copy on each screen and noting the structure behind it. Written in Parlo's own
words; no code, strings, assets or prose were copied from it. It is AGPL, so it
is reference to read, note and close.

Version seen: 0.5.8. Engine counts seen: 21 synthesis, 12 speech to text, 7
dictation, 2 diarisation, 9 translation, plus a language-model page. Its model
config reported 45 models known to the backend.

## The shell

- **Rail, then workspace panel, then page.** The rail switches jobs (voice,
  stories, dubbing, transcribe, workflows, projects, tools, integrations). Each
  workspace brings its own secondary panel: saved voices while cloning, the
  numbered steps while dubbing, the settings tree inside settings. The rail
  footer always shows the current speed/quality level and whether the local
  engine is ready — two facts a user checks constantly.
- **Command palette on one key everywhere**, with page and action search, and a
  visible hint in the header of most workspaces.
- **Settings is a page with its own tree and its own search**, not a modal:
  general, appearance, models (with the six model types nested under it),
  pronunciation, updates, network, sharing, credentials, performance, usage,
  privacy, permissions, storage, about, API, audio tools, logs, support.
- **Honest states everywhere**: disabled, unavailable, needs configuration,
  experimental, needs a restart. Each says which in a short phrase next to the
  control instead of hiding it.

For Parlo: our rail is already grouped; what is missing is (a) a footer status
line with engine + mode, (b) settings search, (c) the model types nested under
Models in the settings navigation, and (d) a small vocabulary of states
(`ready`, `needs setup`, `unavailable`, `experimental`) used consistently on
every page instead of ad-hoc wording.

## Settings, one page at a time

### General
Interface language, and a review mode: pause between pipeline stages so the
transcript and translation can be inspected before the next step. Two options,
described in one sentence each.

Parlo: a review step for dubbing and translation would be a real capability,
but it needs a backend pause. Note as a candidate; not UI-only.

### Appearance
Three theme modes (light, dark, system), seven visual presets shown as
**miniature app cards** with their own colours, light and dark variants of each,
a glass-effect switch, a "keep the sidebar open" switch with a paragraph
explaining exactly when the sidebar collapses and why the switch exists, a font
choice, and a UI scale (90/100/110/125%). A reset-to-default sits at the top
right.

Parlo: our theme is one palette with a light/dark switch. Worth taking: two or
three preset swatch cards rendered from our tokens, a UI scale, and the
"keep the sidebar open" idea for narrow windows — our rail already collapses
and the reason is not written anywhere.

### Models (landing)
A pack card tuned to the machine, a segmented level bar, the models of the
chosen level with an installed-or-download mark and size, a line with what is
already on disk, and one install button for the whole level. Under it a
previews switch (nothing is downloaded until it is on), the six model-type
links, and a download-mirror group: automatic, official, a community mirror,
a latency figure for the chosen server, a test button, and a custom URL field.

Parlo: we now have the pack bar, per-engine facts and a machine-specific
recommendation. Still missing: the mirror with latency test, the previews
switch, and a "what is already on disk" line inside the pack card.

### Model type pages
Each type opens with its count next to the title, a search field, and one
**engine card per engine** that expands into its models. The engine card carries
the engine's licence and commercial badge, availability, and how many of its
models are installed. Rows inside carry the model name, its publisher path,
size, licence badge, a selected marker, and the one action that fits: install,
remove, or nothing when the engine cannot run. Unavailable engines stay in the
list with a sentence saying why.

The dictation page additionally has a top switch to enable dictation and an
echo-cancellation switch, explained with its cost and when to leave it off,
marked experimental.

The language-model page is different on purpose: instead of weights it lists
**capabilities** — cinematic translation, speech-rate fitting, glossary
extraction, delivery-direction analysis, dictation cleanup — each saying
whether it needs configuration, with an "use the active provider" action and
the fallback that applies when it is off.

Parlo: engine cards that expand, the publisher path per model, and the
"capability that needs a provider" pattern for our remote translation
providers. The dictation echo-cancellation idea maps to our dictation page.

### Pronunciation dictionary
Pause handling (fill pauses with the room tone of the recording instead of
digital silence), then a dictionary: entries replace a word with a respelling
before synthesis, so they apply to every engine; scope is global or one
language; a voice's own entries win over the language's; an inline
`[[word|respelling]]` override for a single spot; an add-entry form, a test
sentence box, and JSON export/import.

Parlo: our pronunciation list lives in voice tools. Take the scope, the test
box, the inline override and export/import; the room-tone pause idea belongs
with audiobooks.

### Updates
Says the updater only runs in the desktop app, shows the version, states that
the package is verified before restarting, and that the database is backed up
automatically before a schema upgrade.

Parlo: our updates page exists; add the verification sentence and the backup
promise only if we do them.

### Network
One HTTP/SOCKS proxy field for downloads with the accepted schemes and the note
that it applies to new downloads immediately, plus the audio-tool paths.

Parlo: a proxy setting is a real need behind corporate networks; it belongs
next to our Hugging Face token, not in a separate page.

### Sharing and remote access
Remote backend URL and key with a test, LAN sharing with a PIN and QR code,
backend and sharing ports, an optional private-network tunnel that is off
until switched on, and voice bindings for external agents.

Parlo: out of scope by design (local only). Keep the principle visible on our
pages: loopback by default, nothing shared unless switched on.

### Credentials
Per-source status for the model-host token (encrypted store, environment
variable, CLI), a test button, and per-provider keys for online translators
with their extra fields (base URL, region, profile). Values are never shown
again after saving.

Parlo: we read a Hugging Face token already. A credentials section that shows
**which source the token came from** and a "test now" button is honest and
cheap.

### Performance
The Python interpreter in use with a quick search and manual pick, a system
check that tests memory, disk, GPU, ffmpeg and network and flags blockers
before a download, and **speed/quality per stage** — synthesis, transcription,
dictation, diarisation, translation, language model — each with four levels and
the engine actually behind it; unavailable stages say what to install.

Parlo: one global mode today. Per-stage overrides are the single biggest
capability gap on this list, but they need backend fields first. The system
check is UI-only and worth having before a large download.

### Usage
Local counts: generated takes, audio produced, voices, days of use, split by
mode and by language, with a paragraph saying the numbers come from the local
history and stay on the machine.

Parlo: a small local usage page (minutes dictated, read, translated, meetings)
is honest, needs no network, and gives the home page something to say.

### Privacy
Translator choice (offline only by default), an invisible watermark on
generated audio (on by default, explained, applies to new audio only), a
telemetry opt-in that is **off by default** with exactly what it would send
(engine, language, duration, character count, error types; never text or
audio), and history retention where starred takes are always kept.

Parlo: no telemetry, ever — keep that. Worth taking: retention for recordings
with the same "starred is kept" rule, and a clear statement of what is stored
where.

### Permissions
Explains that the app runs entirely on the device, that permissions are only
used for the listed features, and that permission state can only be read in the
desktop app — in a browser the browser owns the microphone.

Parlo: a short permissions page (microphone, screen capture for meetings,
global shortcut) that says what each is for and where it is granted is a good
trust page.

### Storage
Two moveable locations (voice data and projects; model cache), a disk panel
with free/total, a breakdown by category — model cache, largest models, app
data, engine environments, temporary files — each with its path, size and an
open-folder action, a clear-temporary-files action, database backup, retention,
and a destructive reset that lists exactly what it removes.

Parlo: our storage page shows folder, free space and downloaded bytes. Take the
category breakdown (models by kind, recordings, exports, cache), the
open-folder action, and a reset that names its consequences.

### About
Version with commit, platform, CPU, GPU and whether it is active, memory,
Python, the chosen engine per stage, the data and output folders, and the model
credits with licence links. A self-check, a diagnostics bundle and a copy
button sit at the top.

Parlo: `#/settings/about` lists versions; add compute device, memory, the engine
per stage, a copy-diagnostics button and a credits section with licences —
we already ship licence data for models.

### API
A generated OpenAPI reference for the local server, with the server URL, a
download of the document and client snippets.

Parlo: our local API exists; a read-only page that shows the base URL, the
endpoints we support, and a copy button is enough. It also documents privacy:
what the API can reach.

### Audio tools
Versions and paths of ffmpeg, ffprobe and the video downloader, each with
"use system copy" and "restore bundled version", plus an update action.

Parlo: if we depend on ffmpeg, the same panel (version, path, which one is in
use) prevents a whole class of support questions.

### Logs
Backend and interface tabs, a refresh, a copy-visible-log action, and an
"ask the agent" shortcut.

Parlo: a small log viewer with copy is enough; the ask-the-agent shortcut is not
ours.

### Support
Donation tiers, sponsor wall, the paid tier's scope, and ways to report a bug.

Parlo: not applicable. The lesson is the tone: the free product is the product.

## Workspaces

### Voice cloning
Choose a saved voice or add one: a drop zone that also accepts a click, a
record button, input device and channel pickers, and a note that five to
fifteen seconds of clean speech is what the clone needs. Recent takes sit next
to the recorder.

Parlo: our cloning page has the upload and record; add the "recent takes" strip
and the device/channel pickers, and keep the length guidance visible.

### Design
A free-text description, twelve starting-point chips (narrator, casual, news
anchor, storyteller, corporate, energetic, authoritative, animated child,
whisper, surprised, elder, regional), a details block filled by either, a
demo line to hear it, a text box with a character count, and a synthesis
button that says how long it will take at each quality before it starts.

Parlo: our design page can take the chips and, importantly, the honest time
estimate before generating.

### Dubbing
A two-step rail on the left — load and transcribe, then dub into a language —
with file upload, source language, per-language rows with add-language, engine
and quality choices, and a dialogue toggle. The main area is a side-by-side
original versus dubbed player with language chips and a format list.

Parlo: our dubbing page has the steps. The side-by-side comparison and the
format list are the missing pieces, and they are what makes the feature
believable before a user commits a long render.

### Stories and audiobook
Title, voice, speed, language, output format, cast, production overrides, cover
and details, a per-character track list, a script area where each line gets its
own voice, import, empty-script, automatic playback, and a generate button that
reports estimated duration.

Parlo: audiobooks exist; per-character casting and a duration estimate are the
ideas to take.

### Gallery
Three sources (archetypes, community, my imports), category chips, and cards
with a preview each.

Parlo: our voices page is a catalogue. Category chips plus a one-click preview
per card would make it feel as full without inventing anything.

### Transcribe
Quality level, language, input device, a start-dictation button, an upload
action and a record action, then a list of past transcriptions (empty state
included).

Parlo: our transcribe page is close; the empty state with the three ways to
start is worth copying as behaviour.

### Workflows
Saved chains of steps (speak, translate, export) with run, duplicate, delete,
and a note when the start block needs configuration.

Parlo: not now. Note it as the long-term shape of automation.

### Projects
One hub counting every kind of work — dubs, stories, audiobooks, voice
profiles, transcripts, exports — with filters.

Parlo: our Library is the natural home; a count per kind at the top would make
it a hub instead of a list.

### Tools
Speech-rate adjustment, an A/B voice comparison, direction analysis from a
plain-language note, sound effects, probing a file, format conversion.

Parlo: A/B comparison and speech-rate adjustment fit our voice tools; the rest
is out of scope.

### Integrations
Cards for automation entry points — agents, MCP, container images, editors —
each saying what it is for.

Parlo: one honest card: the local API and what it can reach.

## Patterns worth adopting as behaviour

1. A state vocabulary used everywhere: ready, needs setup, unavailable,
   experimental, needs restart — each with a reason.
2. Per-stage speed/quality, with the engine named next to it.
3. A system check before a large download.
4. Credentials with a visible source and a test button.
5. A mirror list with measured latency.
6. Numbered step rails for multi-stage jobs.
7. Time and size estimates before an expensive action.
8. Local usage numbers, no network.
9. Retention rules that name what is kept.
10. A storage breakdown with open-folder actions.
11. Copy diagnostics and copy logs.
12. Visual theme presets.

## Order I would work in for Parlo

1. Models: expanding engine cards, mirror with latency, previews switch,
   credentials with source and test.
2. Settings: search, about with compute facts and copy diagnostics, log viewer,
   storage breakdown.
3. Dubbing: side-by-side players and format list.
4. Voices: gallery categories, one-click preview, recent takes, design chips,
   A/B comparison.
5. Pronunciation: scope, test sentence, inline override, import/export.
6. Appearance: two or three preset swatches and UI scale.
7. Usage and retention pages.
8. Performance per stage, once the backend grows the fields.

## Guardrails

- Nothing is copied: not a string, not an asset, not a function.
- Numbers Parlo shows are measured on the machine under test, and every
  unavailable thing says why.
- No telemetry, no account, no network call that is not the product.

## Second pass: the details that carry the quality

### A type page, close up (speech to text)
Header: type name, count, search. Then one card per engine: engine title with a
short parenthetical describing what it is and where it runs, a "selected" chip
on the engine currently in use, a "recommended" tag, a licence badge, the
count of its models on disk, and a compute badge (CPU, GPU). Inside the card,
one row per model: name with a parenthetical about speed or language coverage,
a recommended tag where it applies, a commercial-use badge, the publisher path
in small type, the size, and the action that fits — download, installed with a
remove, or a select action when several installed models compete. Selecting a
model is a first-class action, not a side effect of downloading it.

Parlo: our type pages group by engine and show state and size, but we have no
"selected" concept in the UI and no compute badge. Both are in our payload
(`engines[].devices`, and the model state the backend already computes).

### Diarisation, and the honest blocked state
Two engines, one marked non-commercial, both unavailable, each with a sentence
saying what bundle must be installed, and a banner above the list stating that
model-host access is required before either can be installed, with a link to the
place that fixes it. Nothing is hidden and nothing pretends to work.

Parlo: we show a reason per row now; the banner-with-a-link pattern is the
missing half — the reason should say where to go, not only what is wrong.

### Translation, where engines are services too
Nine engines, each either local or online, each row saying which and showing
the state: a local engine that needs weights offers a download, an online
engine that needs a key offers its credentials page, and the active one is
marked as selected. The list mixes model downloads and service configuration
without ever confusing the two.

Parlo: our translation page and the models catalogue are separate. A single
list that says local or online, with the action that fits each, is the honest
shape.

### Gallery
Three sources (built-in archetypes, community, my imports), category chips,
and a filter panel over gender, age, pitch, accent, language and a whisper
flag. Each card is a name, a one-line descriptor of those attributes, and a
"use this voice" action. The whole page is browsable without playing anything.

Parlo: our voices catalogue can take the descriptor line and the filter panel;
the categories are a cheap way to make a long list feel curated.

### Language model, as capabilities
Not weights but capabilities: cinematic translation, speech-rate fitting,
automatic glossary extraction, delivery-direction analysis, dictation cleanup.
Each says whether it needs configuration, offers to use the active provider,
and states the fallback used when it is off.

Parlo: this is the pattern for anything that can run locally or through a
provider — name the capability, say what happens without it, offer one action.

## Command palette, projects, integrations, tools, transcripts

### Command palette
One key opens a search that mixes pages, workspaces, actions (switch theme,
keyboard shortcuts, settings), saved voices, and recent takes with a relative
time and a duration, all in one list. It is the fastest way around the product
and it never needs the mouse.

Parlo: our palette exists and is thinner. To beat it we keep one list but make
every entry actionable and honest: pages, actions, models by name with their
state, voices with their engine, and recent work — with a stable order (recent,
then matching, then the rest) and no promotional row anywhere in it.

### Projects
A hub of counts by kind (dubs, stories, audiobooks, voice profiles,
transcripts, exports) that doubles as the filter bar of the list below, with an
empty state that says there is nothing yet.

Parlo: Library should open with those counts as chips above the list, and each
chip should be the filter. One control instead of two, and the empty state
offers the three ways to start.

### Integrations
Cards for automation entry points, each with a one-line description of what it
does with the app and a link out. Categories across the top.

Parlo: one card, the local API, saying exactly which endpoints exist and that
everything stays on the machine, with a copyable base URL. Smaller, and more
honest than a wall of logos for tools we do not integrate.

### Tools
Direction analysis (plain words in, structured direction out), speech-rate
adjustment, file probing, A/B voice comparison, format conversion, sound
effects.

Parlo: A/B comparison and speech-rate adjustment belong in voice tools. The
direction analyser is the interesting one: a text box that turns "more urgent,
surprised" into the prosody tokens our engines already accept, with the parsed
result shown before anything is generated.

### Transcribe
Quality level, language, input device, then three ways to start: dictate,
upload, record. The list of past transcripts sits underneath, with an empty
state that repeats the three ways.

Parlo: the same three starts, but the empty state should be the three buttons
themselves instead of a sentence about them.

## Where Parlo can go further

This is the part that matters: not a copy, a better version of each idea, in
our own layout and our own words.

### Fewer, clearer states
They use eight or so states (selected, recommended, unavailable, needs
configuration, experimental, needs restart, installed, partial). We use four:
**ready**, **needs a download**, **needs setup**, **unavailable** — each with
one sentence and one action. Fewer states, always the same words, and the
action is never missing.

### One primary action per screen
Their pages often offer install, download, select and remove side by side. Ours
picks the one that moves the user forward (install the missing piece, or start
the job) and keeps the rest as secondary. The primary button is the same shape
and position on every page.

### Selected is a real control
A model that is installed but not in use is a dead end in most apps. We make
"use this one" a first-class button on the model row and show the active model
at the top of its type page, with a way to switch in one click.

### Progress with numbers, not spinners
Downloads show bytes, total and a rough time left, and they keep working while
the user walks to another page. Their app hides the pack download behind a
button and a toast; ours keeps a small progress strip on the Models header that
survives navigation.

### Honest blocking, with the fix attached
When something cannot run, we say why, what to install, the size, and offer the
button right there. No row that only says "unavailable".

### Local-only by default, and it shows
No account, no telemetry, no upsell row, no "pro" chrome. Every page that
touches the network says which call it makes and why. That is a feature we can
state in one line where they need a privacy page.

### Keyboard first
Every page reachable from the palette, every list arrow-key navigable, every
dialog Esc-closable with focus returned. Their palette is excellent; ours
should be the same speed with fewer destinations.

### Our own visual language
They ship seven theme presets. We ship one designed palette, a dark and a light
variant of it, and two optional presets — paper and contrast — so the product
looks like itself in every window instead of looking like a theme store.

### Settings that fit on one hand
Their settings tree has nineteen entries. Ours groups them into five tabs —
models, voices, workspace, privacy, about — with a search box over the whole
set. Nineteen entries is completeness; five is usability.

### Time and size before the expensive click
Every action that costs minutes says how long and how big before it starts
(dubbing render, audiobook, model download). Their design does this for
synthesis; we do it everywhere it applies.

### Nothing to copy, everything to beat
No strings, no assets, no code. The behaviour is the lesson: clear states,
one action, numbers that are measured, and no dead ends.

## The pages behind the palette

The palette lists more than the rail shows; walking those addresses found four
more shapes worth studying.

### Batch dubbing
A drop zone for several videos, target languages, one engine and one voice for
the batch, a switch to keep the background music and effects, and a queue with
three states — running, done, failed — plus a refresh. Adding is refused with a
sentence until at least one video is there.

Parlo: this is the shape our Activity page wants to become for long jobs. One
list, three states, a refresh, and the reason next to a failure.

### Calls, and the readiness checklist
Six requirements to place a call, a line saying how many are ready, a re-check
button, and every unmet row carrying the same short "fix" action that jumps to
the page that solves it. Nothing is a dead end: each blocker is a link.

Parlo: this is the single best pattern in the product for us. Our Setup page
should be exactly this — models ready, microphone ready, engine ready, folder
writable, shortcut free — each with a state and a fix action, and one line at
the top saying how many of how many are done.

### Audiobook
Title, voice, language, output format, cast, a preview plan, production
overrides, cover and details, pronunciation, and a script area, with a create
action and an empty state that says what is missing.

Parlo: our audiobooks page has most of this; the two additions worth taking are
the preview plan (which chapters to hear before rendering everything) and the
pronunciation entry point sitting in the same page as the script.

### The paid page, and the 404
There is a pricing page with seats and a yearly price, and a not-found page that
says the address matches nothing and offers the way home.

Parlo: no paid page, ever, and no upsell row in the shell. The 404 is a real
improvement we can make today: our router currently falls back to Home in
silence, so a mistyped address looks like a working page. Ours should say the
page does not exist, list the five most likely destinations, and keep the rail.

## Two more patterns to beat them on

### Readiness, not settings
They put readiness inside each feature (calls, dictation, models). We put one
readiness list on Setup, shared by every feature, and every page that needs a
missing piece links to that one row instead of repeating the explanation.

### Jobs that survive the page
Their batch queue lives on one page. Ours should live in Activity, with a
progress strip visible from anywhere and a row per job that says what it is,
how far along, and where the result went.

## Third pass: the details that decide whether it feels finished

### The keyboard sheet
A grouped cheat sheet, not a list: navigation on one side, the segment editor on
the other, each row a name and the chord drawn as separate key caps, and a
footer saying the same key opens it anywhere. Shortcuts are discoverable without
reading documentation.

Parlo: we have bindings but no sheet. Ours should be generated from the same
table the handlers use, so it cannot drift, grouped by where it applies
(anywhere, dictation, editor), and reachable with the same key from any page.

### The right rail of details
Stories, audiobooks and design keep their settings in a narrow right column of
**collapsible groups** — cast, preview plan, production overrides, cover and
details, volume, pronunciation — with the primary action pinned below. The main
area stays for the work itself (script, scene, preview). Nothing is buried in a
modal and nothing competes with the text.

Parlo: our audiobook and story pages put everything in the flow. Moving the
secondary choices into a collapsible right rail would let the script own the
screen, and the groups should remember whether they were open.

### Validation written where the mistake is
A missing name under the save button, a missing file under the queue button, a
missing line under generate. The button is not the only thing that explains the
problem: the sentence sits next to it and names exactly what is missing.

Parlo: we already do some of this; the rule to adopt is that every disabled
primary action has a sentence within one line of it saying what unlocks it.

### Counts where they help, and only there
The rail and the projects hub show a count beside the name (profiles,
transcripts, exports), and the settings tree nests the six model types under
models.

Parlo: counts belong on Library and Activity, not on every rail item — a rail
full of zeros is noise. One rule: show a count only when it is above zero, and
never on Settings.

### One language, everywhere
The interface is Portuguese while many strings inside it are English (engine
states, bundle messages, some labels). It reads as two products stitched
together.

Parlo: every string is English and stays English, including backend messages
that reach the screen. When a backend string is not translatable, we rewrite it
in the UI rather than show the raw sentence.

### Grouped settings that remember
Appearance, models and the details rails all remember state between visits
(open groups, chosen level, filter chips). Returning to a page looks like
leaving it.

Parlo: persist the last used mode, filters and open groups in local storage, the
way we already persist the mode choice.

## What a perfect Parlo would look like after all of this

One rail with counts only where they matter. One readiness list on Setup that
every page can point to. Models with a mode bar, engine cards, a selected model
per type, and progress that survives navigation. Voices as a gallery with
descriptors, filters and a preview on every card, plus recent takes next to the
recorder. Dubbing with steps, side-by-side original and dubbed players, a format
list and a time estimate before rendering. Audiobooks with a right rail of
collapsible choices and a preview plan. Library as a hub of counts that are also
filters. Activity as a job list that survives the page. Settings in five tabs
with search. A keyboard sheet generated from the real bindings. A 404 that helps.
And no telemetry, no account, no upsell, in one language, with every number
measured and every blocked path carrying the fix.

## Fourth pass: measurements, panels, empty states

### Measured, not guessed
Body text is 14 px on a 21 px line, and the type scale in practice is 11, 12
and 14 px: captions at 11, secondary at 12, body at 14, with 13 used rarely.
Radii cluster at 8, 10 and 14 px. The canvas is near-black with an almost-white
ink, and the family is Inter. The product is dense and small.

Parlo: we deliberately keep a 13 px floor for secondary text and a 15 px body,
because our users read longer passages and sit further from the screen. Density
is not the goal; legibility at a glance is. Where we can match their efficiency
is spacing: their vertical rhythm is tight (8 px between rows, 12 inside a
card), which is what makes long model lists feel calm.

### The voice panel, item by item
A saved voice is one row: initials in a small square, the name, then a line with
the language and the date it was added, and three icon actions — preview, edit,
delete — that only appear on hover or focus. Recent takes are rows with the
spoken text truncated to one line, a relative time, and the duration. Both lists
are searchable from the palette.

Parlo: our voices list is close; the additions are the initials avatar, the
"language · added date" line, and hover-only actions with keyboard parity.

### Search, honestly observed
The search field sits at the top of each model-type page and above the settings
tree. In the type pages the engine cards stay in place as containers while the
model rows inside are what narrows; the engine list is not replaced by a flat
result list. That keeps the grouping visible while searching, which is the right
call and worth copying as behaviour.

### Empty states that hand you the action
Every empty list names the next move: transcripts offers dictate, upload and
record; projects says there is nothing yet; a script says to add the first line;
a queue says to add a video first; an audiobook says to write or import a
script. None of them is a shrug.

Parlo: our empty states are sentences with a button. The rule to adopt: the
empty state *is* the action — the three start buttons for transcripts, the
record button for takes, the import button for a script — with the sentence
underneath, not above.

### Actions that only appear when useful
Row actions (preview, edit, delete) are hidden until hover or focus, which keeps
a long list quiet without hiding capability. Focus reveals them, so keyboard
users get the same.

Parlo: our rows already reveal on hover in some places; make it a rule, and make
focus-visible reveal the same set.

### The selected model, again
On the speech-to-text page the engine in use carries a selected chip and the
models inside carry a select action when several are installed. Selecting is how
a user changes what runs, and it is not buried in a menu.

Parlo: this is the one functional gap in our model pages. The backend already
reports which model is in use per kind; the UI needs a "use this" button and a
selected chip.

## Section by section: the lesson and our better version

| Section | What it teaches | What we do instead |
| --- | --- | --- |
| Rail + workspace panels | Keep the working context next to the rail | Same, plus counts only when above zero |
| Command palette | One key, everything searchable | Same, including models and voices, no promo rows |
| Settings tree | Completeness, nested model types | Five tabs plus search over everything |
| Appearance | Presets you can see | Two presets and one designed default, our palette |
| Models pack card | One level, one button, honest sizes | Same, plus progress that survives navigation |
| Type pages | Engines as containers, selected chip, reasons | Same, with four states and a fix on every blocker |
| Pronunciation | Scope, test box, import/export | Same, plus inline override shown in the editor |
| Performance | Per-stage level | Later, once the backend has the field |
| Storage | Categories, open folder, honest reset | Same, with sizes per kind and a named reset |
| About | Compute facts, credits, copy diagnostics | Same, from data we already have |
| Logs | Two sources, copy | One log, search and copy |
| Privacy | Defaults explained, retention rules | No telemetry at all, retention with starred kept |
| Credentials | Source of the token, test button | Same, never showing the value again |
| Dubbing | Steps, side-by-side, formats, estimates | Same, with a time estimate before rendering |
| Stories/audiobook | Right rail of collapsible choices | Same, remembering open groups |
| Gallery | Categories, filters, descriptors | Same, plus preview on focus |
| Projects | Counts as filters | Library chips that filter |
| Batch queue | Three states, refresh | Activity as the queue, visible anywhere |
| 404 | Says it is missing and offers a way | Ours does this too, with the five likely pages |
| Keyboard sheet | Grouped, from one source | Generated from our bindings table |

### First run
There is no welcome route in the web surface: readiness is spread across the
features that need it (a dictation switch, a calls checklist, the model pack
card). The desktop shell handles the very first start.

Parlo: our five-step welcome is better than nothing, and it stays. What changes
is afterwards: Setup becomes the standing readiness list, so a user who skipped
the wizard still finds the same five checks in one place instead of discovering
them one failure at a time.
