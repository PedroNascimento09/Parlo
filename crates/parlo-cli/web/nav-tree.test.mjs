import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const require = createRequire(import.meta.url);
const routes = require("./routes.js");
const here = dirname(fileURLToPath(import.meta.url));
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");

test("a leaf deep link keeps both levels", () => {
  const settings = routes.parseHash("#settings/models/library");
  assert.equal(settings.route, "settings");
  assert.equal(settings.settingsTab, "models");
  assert.equal(settings.settingsLeaf, "library");
  assert.equal(settings.canonical, "settings/models/library");

  const voice = routes.parseHash("#voice-studio/compare");
  assert.equal(voice.route, "voice-studio");
  assert.equal(voice.voiceLeaf, "compare");
  assert.equal(voice.canonical, "voice-studio/compare");

  const legacy = routes.parseHash("#library/voice/packs");
  assert.equal(legacy.route, "voice-studio");
  assert.equal(legacy.canonical, "voice-studio/packs");

  const old = routes.parseHash("#voice/compare");
  assert.equal(old.route, "voice-studio");
  assert.equal(old.canonical, "voice-studio/compare");
});

test("the old dubbing link opens the dubbing tab", () => {
  const dub = routes.parseHash("#library/dub");
  assert.equal(dub.route, "library");
  assert.equal(dub.libraryTab, "files");
  assert.equal(dub.canonical, "library/files");
});

test("an unknown leaf falls back to the page above it", () => {
  const missing = routes.parseHash("#settings/models/nope");
  assert.equal(missing.settingsLeaf, "");
  assert.equal(missing.canonical, "settings/models");
  const stray = routes.parseHash("#library/files/voices");
  assert.equal(stray.libraryLeaf, "");
  assert.equal(stray.canonical, "library/files");
});

test("every menu entry resolves to the page it names", () => {
  const tree = app.slice(app.indexOf("const NAV_TREE = {"), app.indexOf("const navSub ="));
  const hashes = [...tree.matchAll(/hash: "([a-z/]+)"/g)].map((match) => match[1]);
  assert.ok(hashes.length >= 20, "the tree carries the sections and their leaves");
  for (const hash of hashes) {
    const parsed = routes.parseHash("#" + hash);
    assert.equal(parsed.canonical, hash, hash + " is not a page of its own");
  }
});

test("the menu is rendered into the sidebar, not into the pages", () => {
  assert.match(index, /<nav class="rail-sub" id="nav-sub"/);
  assert.match(app, /navSub\.replaceChildren\(\)/);
  assert.match(app, /document\.getElementById\("crumbs"\)/);
});
