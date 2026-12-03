import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");

function meetingsPage() {
  const start = index.indexOf('id="meetings"');
  const end = index.indexOf('id="retention"');
  assert.ok(start >= 0 && end > start, "the meetings page sits before retention");
  return index.slice(start, end);
}

test("the meetings page keeps one control, not a wall of them", () => {
  const page = meetingsPage();
  assert.match(page, /id="meeting-title"/);
  assert.match(page, /id="meeting-live"/);
  assert.match(page, /id="meeting-pause"/);
  assert.doesNotMatch(page, /data-subnav/);
  assert.doesNotMatch(page, /id="meeting-speakers"/);
  assert.doesNotMatch(app, /const speakers = Number\.parseInt\(meetingSpeakers\.value/);
});

test("the rare meeting tools fold away", () => {
  const page = meetingsPage();
  assert.match(
    index,
    /<details class="more section" id="meeting-import-label">/,
    "the import block is a disclosure",
  );
  assert.match(index, /<details class="more section settings-nested" id="retention">/);
  assert.match(page, /id="meeting-search"/);
  assert.match(page, /id="meeting-list"/);
});

test("the page says where a meeting really starts", () => {
  const page = meetingsPage();
  assert.match(page, /id="meeting-pad-note"/);
  assert.match(page, /id="meeting-key"/);
  assert.match(app, /meetingKeyEl\.textContent = values\.meeting/);
});

test("the model rows hide their reference numbers", () => {
  assert.match(app, /className = "models-detail"/);
  assert.match(app, /detail\.append\(reason\)/);
  assert.match(app, /detail\.append\(quality\)/);
});
