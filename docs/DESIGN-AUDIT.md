# Design audit

What the interface looked like before the redesign, measured on the real app
(`parlo serve`, `http://127.0.0.1`, 1440×900, light and dark). Screenshots:
`design-review/before/`.

## What made it read as AI-generated

1. **Hand-written SVG illustrations.** `web/illustrations.js` drew nine pastel
   scenes and the Home, Dictation and Audio & Media headers placed them as the
   largest object on the page. Nothing on those pages is the tool.
2. **Pastel rainbow.** `--art-coral`, `--art-butter`, `--art-sky`, `--art-sage`,
   `--art-lavender`, `--art-orange` tinted the four Home cards and the art
   glyphs. Six accent hues competing with the single `--signal`.
3. **Serif everywhere.** The last CSS layer set `--font-display: Georgia` and
   applied it to every page title, settings heading, studio title and brand, so
   the whole product read as an editorial site rather than a tool.
4. **A card for every block.** Home was five stacked sections: greeting, four
   illustrated "What would you like to do?" cards, an "Explore Parlo" pill row,
   a "Hold and speak" card and a readiness card. Audio & Media was a 2×2 grid of
   132px illustrated cards. Dictation was two cards of prose.
5. **Brochure copy inside the tool.** "Your voice workspace is ready.
   Everything here runs on this computer, and nothing leaves it." sat under the
   greeting on Home and the privacy promise was repeated in every lede.
6. **Pages that explain instead of let you act.** `#dictation` had no control
   that dictates. It showed a keycap, four state descriptions and three links.
7. **No primary action.** Home had four equal cards and two equal "Continue"
   paths; nothing was visually first.
8. **A broken shell.** Two sidebar columns share a 224px masthead: the 224px
   section rail painted over the contextual column, so on Settings the section
   tree rendered underneath the page and the "SETTINGS" kicker overlapped the
   `Models` title (see `before/settings-models-light.png`).

## Inconsistencies between pages

- Buttons: `.install` was solid in some pages, a pill elsewhere, and
  `.swap`/`.quiet` changed height and radius per section.
- Page headers: Home centred its greeting with a search button; other pages
  left-aligned a kicker + `h1` + lede; Settings repeated the kicker twice.
- Cards used four radii (10, 12, 14, 16, 18px) and three shadow levels.
- Empty states: Home used a plain sentence, Library a dashed box, Insights a
  centred block.

## Backend surface the UI relies on (unchanged by the redesign)

| Page | Calls |
| --- | --- |
| Home | `/state`, `/history`, `/settings`, `/update`, `/onboarding` |
| Dictation | `/state`, `/settings`, `POST /dictate` |
| Live | `/live/state`, `/live/device`, `POST /live/translate`, `POST /live/captions`, `/voices/engines` |
| Voice Studio / Library | `/voices/engines`, `POST /voices/engines/select`, `POST /voices/engines/licence`, `/voices/catalogue`, `/voices/presets`, `POST /voices/say`, `/voices/history`, `/voice/*` |
| Audio & Media | `/dub/*`, `/batch/*`, `/stories/*`, `POST /dictate`, `/media/*` |
| Meetings | `/meetings`, `POST /meeting/*`, `POST /memory/ask` |
| Library | `/history`, `/history/export`, `/voices/history` |
| Activity | `/activity/downloads`, `/activity/jobs`, `/activity/sessions`, `/activity/errors` (3 s poll) |
| Insights | `/history` |
| API | `/api/endpoints`, `/api/tokens`, `/api/requests`, `/api/diagnostics`, `POST /api/ping` |
| Settings | `/settings`, `/models`, `/update`, `/autostart`, `/vocabulary`, `/locale`, `/intelligence` |

All of them stay; the redesign adds no route.

## Element ids and shortcuts the tests and the JS depend on

`#status-shortcut`, `#status-undo-shortcut`, `#home-recent-list`,
`#home-recent-empty`, `#home-setup*`, `#home-mic*`, `#home-engine`,
`#home-model`, `#home-drop*`, `#home-palette`, `#nav-sub`, `#nav-search`,
`#nav-empty`, `#nav-toggle`, `#nav-open`, `#crumbs`, `#palette-open`,
`.action-card[href]` (four of them, one per entry point), `.stage-sub`,
`data-i18n="home.lede"`, `data-i18n="home.hint"`.

Global shortcuts: dictation `Ctrl+Alt+D`, hands-free `Ctrl+Alt+Shift+D`,
captions `Ctrl+Alt+C`, undo `Ctrl+Alt+Z`, meeting pad `Ctrl+Alt+Shift+M`.

## Tests that read the web UI

`routes.test.js`, `nav-tree.test.mjs`, `nav-focus.test.mjs`,
`home.test.mjs`, `home-copy.test.mjs`, `mic-check.test.mjs`,
`onboarding-pages.test.js`, `onboarding-short.test.mjs`,
`gate-plain-language.test.mjs`, `voices-pages.test.js`,
`live-pages.test.js`, `api-pages.test.js`, `activity-pages.test.js`,
`meetings-page.test.mjs`, `logs-page.test.mjs`, `known-app.test.mjs`,
`history-insert.test.mjs`, `clone-i18n.test.mjs`, `sweep.test.mjs`,
`first-load.test.mjs`, `meeting-pad.test.mjs`.

## Contradictions between the directive and the code

- The directive asks for one 232px sidebar with sub-pages as in-page tabs.
  The router gives every section its own contextual page list
  (`type: name/leaf`), and Settings' sections are long-form pages rather than
  tabs. Removing the contextual column would drop navigation the router already
  supports, so the redesign keeps it as a second, quieter column that only
  appears when the section has pages under it.
- The directive says the interface language is English. The build ships 21
  locales through `/locale`. English is the base and every new string is
  English; the locale layer is kept, because removing it would be a product
  regression.
- The Voice Library route is `voice-library`, not `voice-library`/`library`;
  the directive's "Explore · Engines · Presets · History" maps onto the
  existing `engines`, `presets`, `synthesize`, `history` tabs.
