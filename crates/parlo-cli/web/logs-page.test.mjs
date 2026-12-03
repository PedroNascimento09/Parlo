import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(import.meta.url);
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");
const routes = require("./routes.js");

test("the logs page is a reachable settings route", () => {
  assert.equal(routes.parseHash("#settings/advanced/logs").settingsLeaf, "logs");
  assert.ok(index.includes('<section class="settings" id="logs"'));
  assert.match(app, /hash: "settings\/advanced\/logs"/);
});

test("the page is bounded and says so", () => {
  assert.match(app, /const limit = payload\.limit \|\| 200;/);
  assert.match(app, /\(payload\.entries \|\| \[\]\)\.slice\(0, limit\)/);
  assert.match(index, /The last 200 starts/);
});

test("the page has a copy button wired to the list", () => {
  assert.match(index, /<button id="logs-copy" class="swap" type="button">Copy<\/button>/);
  assert.match(app, /document\.getElementById\("logs-copy"\)\.addEventListener\("click"/);
  assert.match(app, /navigator\.clipboard\s*\.writeText\(logsList\.textContent/);
});

test("the page reads only the event fields and never a transcript", () => {
  assert.match(app, /entries\.map\(describeLog\)/);
  assert.match(app, /entry\.location/);
  assert.doesNotMatch(app, /logsList[\s\S]{0,200}transcript/i);
  assert.match(index, /No audio, no transcript and no setting is kept here\./);
});
