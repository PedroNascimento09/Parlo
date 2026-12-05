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

test("the rail carries ten destinations", () => {
  const nav = index.slice(index.indexOf('<nav class="rail"'), index.indexOf("</nav>"));
  const routes = [...nav.matchAll(/data-route="([a-z]+)"/g)].map((match) => match[1]);
  assert.deepEqual(routes, [
    "home",
    "meetings",
    "live",
    "voice",
    "voices",
    "library",
    "activity",
    "insights",
    "api",
    "settings",
  ]);
});

test("the two secondary screens stay one click away", () => {
  assert.match(index, /<a class="home-link" href="#voice" data-i18n="nav.voice">/);
  assert.match(index, /<a class="home-link" href="#insights"/);
  assert.ok(routeSource.includes("^library"), "the old library/voice links still resolve");
});

test("the number keys follow the rail", () => {
  assert.match(
    app,
    /const ROUTE_KEYS = \{[\s\S]*?0: "voices",\s*1: "home",\s*2: "meetings",\s*3: "live",\s*4: "voice",\s*5: "library",\s*6: "activity",\s*7: "insights",\s*8: "api",\s*9: "settings",\s*\};/
  );
  for (const [number, route] of [
    ["0", "voices"],
    ["1", "home"],
    ["2", "meetings"],
    ["3", "live"],
    ["4", "voice"],
    ["5", "library"],
    ["6", "activity"],
    ["7", "insights"],
    ["8", "api"],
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
