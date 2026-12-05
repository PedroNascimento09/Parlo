import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");
const routeSource = readFileSync(join(here, "routes.js"), "utf8").replace(/\r\n/g, "\n");
const css = readFileSync(join(here, "app.css"), "utf8").replace(/\r\n/g, "\n");

test("the rail carries twelve destinations in six groups", () => {
  const nav = index.slice(index.indexOf('<nav class="rail"'), index.indexOf("</nav>"));
  const routes = [...nav.matchAll(/data-route="([a-z-]+)"/g)].map((match) => match[1]);
  assert.deepEqual(routes, [
    "home",
    "dictation",
    "live",
    "voice-studio",
    "voice-library",
    "audio-media",
    "meetings",
    "library",
    "activity",
    "insights",
    "api",
    "settings",
  ]);
  const groups = [...nav.matchAll(/data-group="([a-z]+)"/g)].map((match) => match[1]);
  assert.deepEqual(groups, ["workspace", "create", "organize", "insights", "developer", "preferences"]);
});

test("the create screens stay one click from the home page", () => {
  assert.match(index, /<a href="#voice-studio\/[a-z]+">Voice Studio<\/a>/);
  assert.match(index, /<a href="#voice-library\/[a-z]+">Voice Library<\/a>/);
  assert.match(index, /<a href="#audio-media">Audio &amp; Media<\/a>/);
  assert.ok(routeSource.includes("^library"), "the old library/voice links still resolve");
  assert.ok(routeSource.includes('voice: "voice-studio"'), "the old voice link resolves");
});

test("the number keys follow the rail", () => {
  assert.match(
    app,
    /const ROUTE_KEYS = \{[\s\S]*?0: "voice-library",\s*1: "home",\s*2: "dictation",\s*3: "live",\s*4: "voice-studio",\s*5: "audio-media",\s*6: "meetings",\s*7: "library",\s*8: "activity",\s*9: "settings",\s*\};/
  );
  for (const [number, route] of [
    ["0", "voice-library"],
    ["1", "home"],
    ["2", "dictation"],
    ["3", "live"],
    ["4", "voice-studio"],
    ["5", "audio-media"],
    ["6", "meetings"],
    ["7", "library"],
    ["8", "activity"],
    ["9", "settings"],
  ]) {
    assert.match(index, new RegExp(`data-route="${route}" aria-keyshortcuts="Alt\\+${number}"`));
  }
});

test("the menu sits in a sidebar that folds away", () => {
  const header = index.slice(index.indexOf('<header class="masthead"'), index.indexOf("</header>"));
  assert.match(header, /id="nav-sub"/);
  assert.match(app, /const NAV_TREE = \{/);
  assert.match(header, /<button class="nav-toggle" id="nav-toggle"/);
  assert.match(index, /<button class="nav-open" id="nav-open"/);
  assert.match(index, /localStorage\.getItem\("parlo\.nav"\)/);
  assert.match(app, /localStorage\.setItem\("parlo\.nav"/);
  assert.match(css, /body\.nav-closed \{\s*padding-left: 0;/);
});
