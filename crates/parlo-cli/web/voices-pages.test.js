const test = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { dirname, join } = require("node:path");

const { parseHash, VOICES_TABS } = require("./routes.js");

const here = __dirname;
const read = (name) => readFileSync(join(here, name), "utf8").replace(/\r\n/g, "\n");
const index = read("index.html");
const app = read("app.js");
const script = read("voices.js");
const css = read("app.css");
const routes = read("../src/serve/routes/voices.rs");
const pages = read("../src/serve/routes/pages.rs");
const serve = read("../src/serve/mod.rs");
const inventory = read("../src/serve/inventory.rs");
const voicesModule = read("../src/voices.rs");

const subPages = {
  engines: [
    "voices-engines-state",
    "voices-engines-filter",
    "voices-engines-refresh",
    "voices-engines-list",
    "voices-engines-note",
  ],
  presets: [
    "voices-presets-state",
    "voices-presets-name",
    "voices-presets-voice",
    "voices-presets-speed",
    "voices-presets-create",
    "voices-presets-refresh",
    "voices-presets-list",
    "voices-presets-note",
  ],
  synthesize: [
    "voices-synthesize-state",
    "voices-synthesize-text",
    "voices-synthesize-voice",
    "voices-synthesize-speed",
    "voices-synthesize-send",
    "voices-synthesize-result",
    "voices-synthesize-note",
  ],
  history: [
    "voices-history-state",
    "voices-history-refresh",
    "voices-history-clear",
    "voices-history-list",
    "voices-history-note",
  ],
};

test("the rail carries the voices section and the router knows its four pages", () => {
  assert.ok(index.includes('href="#voice-library"'), "the rail has no voice library link");
  assert.ok(index.includes('data-route="voice-library"'), "the voices link names no route");
  assert.ok(
    index.includes('data-route="voice-library" aria-keyshortcuts="Alt+0"'),
    "the voices link has no shortcut",
  );
  assert.deepEqual(VOICES_TABS, ["engines", "presets", "synthesize", "history"]);
  assert.equal(parseHash("#voices").canonical, "voice-library/engines");
  assert.equal(parseHash("#voices/presets").canonical, "voice-library/presets");
  assert.equal(parseHash("#voices/synthesize").canonical, "voice-library/synthesize");
  assert.equal(parseHash("#voices/history").canonical, "voice-library/history");
  assert.equal(parseHash("#voices/nonsense").canonical, "voice-library/engines");
});

test("the sub menu lists the four pages and the rail files them under create", () => {
  const start = app.indexOf("const NAV_TREE = {");
  const tree = app.slice(start, app.indexOf("  api: [", start));
  for (const tab of VOICES_TABS) {
    assert.ok(tree.includes(`voice-library/${tab}`), `${tab} has no sub menu entry`);
  }
  assert.ok(app.includes('"voice-library": ["nav.voices", "Voice Library"]'), "the section has no title");
  assert.ok(
    app.includes('["create", "Create", ["voice-studio", "voice-library", "audio-media"]]'),
    "voices is filed outside create",
  );
});

test("every sub page is a section with the controls it claims", () => {
  for (const [tab, ids] of Object.entries(subPages)) {
    const start = index.indexOf(`id="voices-${tab}"`);
    assert.ok(start > -1, `${tab} has no section`);
    const next = index.indexOf("<section", start + 10);
    const panel = index.slice(start, next > -1 ? next : undefined);
    for (const id of ids) {
      assert.ok(panel.includes(`id="${id}"`), `${id} is not on the ${tab} page`);
    }
    assert.ok(
      panel.includes('role="status"') || panel.includes('aria-live="polite"'),
      `${tab} never announces its state`,
    );
  }
});

test("the router hides the pages the reader is not on", () => {
  assert.ok(
    app.includes(
      '"voice-library": [\n    "voices",\n    "voices-engines",\n    "voices-presets",\n    "voices-synthesize",\n    "voices-history",\n  ]',
    ),
    "the router does not know the voices pages",
  );
  assert.ok(app.includes("function showVoicesTab"));
  assert.ok(app.includes("showVoicesTab(voicesTab)"));
  assert.ok(app.includes("voicesTab = parsed.voicesTab"));
});

test("every voices control is read by the script that makes it work", () => {
  for (const ids of Object.values(subPages)) {
    for (const id of ids) {
      assert.ok(script.includes(`"${id}"`), `${id} is never read by voices.js`);
    }
  }
  for (const call of [
    'voicesRequest("/voices/engines")',
    'voicesRequest("/voices/engines/select"',
    'voicesRequest("/voices/engines/licence"',
    'voicesRequest("/voices/catalogue")',
    'voicesRequest("/voices/presets"',
    'voicesRequest("/voices/presets/delete"',
    'voicesRequest("/voices/say"',
    'voicesRequest("/voices/history")',
    'voicesRequest("/voices/history/clear"',
    '"/voices/audio/" + encodeURIComponent(id)',
  ]) {
    assert.ok(script.includes(call), `voices.js never calls ${call}`);
  }
  assert.ok(script.includes('Authorization: "Bearer "'), "the pages forget the token");
});

test("the routes the voices pages call are the routes the server answers", () => {
  for (const path of [
    "/voices/engines",
    "/voices/engines/select",
    "/voices/engines/licence",
    "/voices/catalogue",
    "/voices/presets",
    "/voices/presets/delete",
    "/voices/say",
    "/voices/history",
    "/voices/history/clear",
  ]) {
    assert.ok(routes.includes(`"${path}"`), `the server has no ${path}`);
    assert.ok(inventory.includes(`"${path}"`), `${path} is missing from the inventory`);
  }
  assert.ok(routes.includes('path.starts_with("/voices/audio/")'), "no audio route");
  assert.ok(inventory.includes('"/voices/audio/ID"'), "the audio route is missing from the inventory");
  assert.ok(routes.includes("authorised(headers, token)"), "the section forgets the token");
});

test("the voices script is served by the app it is written for", () => {
  assert.ok(index.includes('<script src="/voices.js"></script>'));
  assert.ok(serve.includes('include_str!("../../web/voices.js")'));
  assert.ok(pages.includes('"/voices.js"'), "the router does not serve voices.js");
  assert.ok(pages.includes("text/javascript"));
});

test("each state has a style and the section only asks when it is open", () => {
  for (const selector of [".voices-root", ".voices-result", ".voices-result audio"]) {
    assert.ok(css.includes(selector), `${selector} has no style`);
  }
  assert.ok(script.includes("onVoicesRoute()"), "the pages ask the server on every route");
  assert.ok(script.includes("No engine matches that filter."), "a filtered-out list says nothing");
  assert.ok(script.includes("No preset yet:"), "the empty preset list says nothing");
  assert.ok(script.includes("No synthesis yet."), "the empty history says nothing");
  assert.ok(script.includes("is-armed"), "clear has no second click");
  assert.ok(script.includes("dataset.tone"), "the state line has no tone the styles can paint");
  assert.ok(
    script.includes("ParloRoutes.parseHash(location.hash).voicesTab"),
    "the section does not load itself when it is opened by a link",
  );
});

test("a gated engine asks for its licence in a dialog that can cancel it", () => {
  for (const id of [
    "licence-dialog",
    "licence-dialog-title",
    "licence-dialog-body",
    "licence-dialog-terms",
    "licence-dialog-accept",
    "licence-dialog-decline",
  ]) {
    assert.ok(index.includes(`id="${id}"`), `${id} is missing from the dialog`);
  }
  assert.ok(index.includes("<dialog"), "the licence is not a dialog");
  assert.ok(index.includes('class="licence-dialog"'), "the dialog has no class to style it");
  assert.ok(script.includes("showModal()"), "the dialog never opens as a modal");
  assert.ok(script.includes('licence_required'), "a refusal is not recognised");
  assert.ok(script.includes("decideLicence(true)"), "accepting is not wired");
  assert.ok(script.includes("decideLicence(false)"), "declining is not wired");
  assert.ok(
    script.includes('\"cancel\", (event) => {'),
    "Escape does not cancel the decision",
  );
  assert.ok(
    script.includes("the licence was not accepted and "),
    "declining does not say what happened",
  );
  assert.ok(css.includes(".licence-dialog"), "the dialog has no style");
  assert.ok(css.includes("dialog::backdrop"), "the dialog has no backdrop");
  assert.ok(
    routes.includes("licence_required"),
    "the server never asks for a licence decision",
  );
});

test("the section is backed by a catalogue that is more than the eight engines", () => {
  assert.ok(voicesModule.includes("pub fn engines()"));
  assert.ok(voicesModule.includes("pub fn say_with<F>"));
  assert.ok(voicesModule.includes("pub fn history()"));
  assert.ok(voicesModule.includes("pub struct Preset"));
  assert.ok(voicesModule.includes("crate::synth::speak_paced"));
});
