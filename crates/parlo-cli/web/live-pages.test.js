const test = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { dirname, join } = require("node:path");

const { parseHash, LIVE_TABS } = require("./routes.js");

const here = __dirname;
const read = (name) => readFileSync(join(here, name), "utf8").replace(/\r\n/g, "\n");
const index = read("index.html");
const app = read("app.js");
const live = read("live.js");
const routes = read("../src/serve/routes/live.rs");
const pages = read("../src/serve/routes/pages.rs");
const serve = read("../src/serve/mod.rs");

const subPages = {
  translate: [
    "live-translate-from",
    "live-translate-to",
    "live-translate-start",
    "live-translate-stop",
    "live-translate-state",
    "live-translate-heard",
    "live-translate-out",
    "live-translate-recogniser",
  ],
  mic: [
    "live-mic-state",
    "live-mic-check",
    "live-mic-copy",
    "live-mic-devices",
    "live-mic-instruction",
  ],
  captions: [
    "live-captions-start",
    "live-captions-stop",
    "live-captions-open",
    "live-captions-state",
    "live-captions-lines",
    "live-captions-recogniser",
  ],
};

test("the rail carries the live section and the router knows its three sub pages", () => {
  assert.ok(index.includes('href="#live"'), "the rail has no live link");
  assert.ok(index.includes('data-route="live"'), "the live link names no route");
  assert.deepEqual(LIVE_TABS, ["translate", "mic", "captions"]);
  assert.equal(parseHash("#live").canonical, "live/translate");
  assert.equal(parseHash("#live/mic").canonical, "live/mic");
  assert.equal(parseHash("#live/captions").canonical, "live/captions");
  assert.equal(parseHash("#live/nonsense").canonical, "live/translate");
});

test("the sub menu lists the three pages under their own hashes", () => {
  const tree = app.slice(app.indexOf("const NAV_TREE = {"), app.indexOf("const NAV_GROUPS"));
  for (const tab of LIVE_TABS) {
    assert.ok(tree.includes(`live/${tab}`), `${tab} has no sub menu entry`);
  }
  assert.ok(app.includes('live: ["nav.live", "Live"]'), "the section has no title");
  assert.ok(app.includes('["workspace", "Workspace", ["home", "dictation", "live"]]'));
});

test("every sub page is a section with the controls it claims", () => {
  for (const [tab, ids] of Object.entries(subPages)) {
    const start = index.indexOf(`id="live-${tab}"`);
    assert.ok(start > -1, `${tab} has no section`);
    const next = index.indexOf("<section", start + 10);
    const panel = index.slice(start, next > -1 ? next : undefined);
    for (const id of ids) {
      assert.ok(panel.includes(`id="${id}"`), `${id} is not on the ${tab} page`);
    }
    assert.ok(
      panel.includes("role=\"status\"") || panel.includes("aria-live=\"polite\""),
      `${tab} never announces its state`,
    );
  }
});

test("the router hides the two pages the reader is not on", () => {
  assert.ok(app.includes('live: ["live", "live-translate", "live-mic", "live-captions"]'));
  assert.ok(app.includes("function showLiveTab"));
  assert.ok(app.includes("showLiveTab(liveTab)"));
  assert.ok(app.includes('liveTab = parsed.liveTab'));
});

test("every live control is read by the script that makes it work", () => {
  for (const ids of Object.values(subPages)) {
    for (const id of ids) {
      assert.ok(live.includes(`"${id}"`), `${id} is never read by live.js`);
    }
  }
  for (const call of [
    'liveRequest("/live/state")',
    'liveRequest("/live/device")',
    'liveRequest("/live/translate"',
    'liveRequest("/live/captions"',
  ]) {
    assert.ok(live.includes(call), `live.js never calls ${call}`);
  }
});

test("the routes the live pages call are the routes the server answers", () => {
  for (const path of ["/live/state", "/live/device", "/live/translate", "/live/captions"]) {
    assert.ok(live.includes(`"${path}`), `live.js does not call ${path}`);
    assert.ok(routes.includes(`"${path}"`), `the server has no ${path}`);
  }
  assert.ok(live.includes('Authorization: "Bearer "'), "the live pages forget the token");
});

test("the live script is served by the app it is written for", () => {
  assert.ok(index.includes('<script src="/live.js"></script>'));
  assert.ok(serve.includes('include_str!("../../web/live.js")'));
  assert.ok(pages.includes('"/live.js"'), "the router does not serve live.js");
  assert.ok(pages.includes("text/javascript"));
});

test("the section refuses to look alive when it is not", () => {
  assert.ok(live.includes('"Stopped. Nothing is being heard."'), "there is no stopped state");
  assert.ok(live.includes('"error"'), "a failure has no state");
  assert.ok(
    live.includes("The microphone did not open: "),
    "a refused microphone is not named",
  );
  assert.ok(live.includes("liveMicCopy.disabled = !command"), "the copy button can copy nothing");
  assert.ok(
    live.includes("dataset.tone"),
    "the state line has no tone the styles can paint",
  );
  assert.ok(live.includes("onLiveRoute()"), "the pages ask the server on every route");
});
