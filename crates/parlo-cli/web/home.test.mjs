import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");
const css = readFileSync(join(here, "app.css"), "utf8").replace(/\r\n/g, "\n");
const localesMeta = JSON.parse(readFileSync(join(here, "locales/meta.json"), "utf8"));

function homeCard() {
  const start = index.indexOf('class="home-primary"');
  const end = index.indexOf('class="home-card-grid');
  assert.ok(start >= 0 && end > start, "the shortcut card sits above the quick actions");
  return index.slice(start, end);
}

test("home leads with the shortcut instead of a recording widget", () => {
  const card = homeCard();
  assert.match(card, /id="status-shortcut"/);
  assert.match(card, /data-i18n="home\.hold"/);
  assert.doesNotMatch(card, /home-take/);
  assert.doesNotMatch(index, /id="home-take-record"/);
  assert.doesNotMatch(app, /startHomeTake|finishHomeTake|releaseHomeTake/);
  assert.doesNotMatch(css, /\.home-take/);
});

test("the card shows the sentences the shortcut already wrote", () => {
  const card = homeCard();
  assert.match(card, /id="home-recent-list"/);
  assert.match(card, /id="home-recent-empty"/);
  assert.match(card, /data-i18n="home\.nothing"/);
  assert.match(app, /homeRecentEmpty\.hidden = entries\.length > 0;/);
  assert.doesNotMatch(index, /id="home-recent" hidden/);
});

test("leaving the home screen releases the microphone", () => {
  assert.match(app, /if \(parsed\.route !== "home"\) \{\n    stopHomeMicCheck\(\);/);
});

test("the removed control left no words behind", () => {
  for (const code of localesMeta.locales) {
    const strings = JSON.parse(readFileSync(join(here, `locales/${code}.json`), "utf8"));
    assert.equal(strings["home.takeStart"], undefined, `${code} still carries home.takeStart`);
    assert.equal(strings["home.takeHint"], undefined, `${code} still carries home.takeHint`);
    assert.equal(typeof strings["home.nothing"], "string", `${code} misses the empty line`);
  }
});

test("the home microphone state exists before the first route runs", () => {
  const boot = app.indexOf("\nrouteNow();\n");
  const declaration = app.indexOf("let homeMicFrame = null;");
  assert.ok(boot > 0, "the page runs a route on load");
  assert.ok(declaration > 0, "homeMicFrame is declared");
  assert.ok(declaration < boot, "homeMicFrame must be declared before the first route runs");
});
