import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const pad = readFileSync(join(here, "meeting-pad.html"), "utf8").replace(/\r\n/g, "\n");
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");
const pages = readFileSync(join(here, "../src/serve/routes/pages.rs"), "utf8").replace(/\r\n/g, "\n");
const serve = readFileSync(join(here, "../src/serve/mod.rs"), "utf8").replace(/\r\n/g, "\n");
const conf = readFileSync(join(here, "../../parlo-app/tauri.conf.json"), "utf8");

test("the engine serves the pad on loopback", () => {
  assert.match(serve, /const MEETING_PAD: &str = include_str!\("\.\.\/\.\.\/web\/meeting-pad\.html"\)/);
  assert.match(pages, /path == "\/meeting-pad" \|\| path == "\/meeting-pad\.html"/);
  assert.match(pages, /MEETING_PAD\.replace\("__PARLO_VERSION__", VERSION\)/);
});

test("the pad starts and stops a real meeting", () => {
  assert.match(pad, /fetch\("\/meeting\/start"/);
  assert.match(pad, /fetch\("\/meeting\/window"/);
  assert.match(pad, /"x-parlo-meeting": meetingId/);
  assert.match(pad, /fetch\("\/meetings", \{\s*cache: "no-store",\s*headers: \{ Authorization: "Bearer " \+ token \},\s*\}\)/);
  assert.match(pad, /id="action"/);
  assert.match(pad, /data-i18n="pad\.start">Start meeting</);
});

test("the pad hides itself and keeps recording in the background", () => {
  assert.match(pad, /data-i18n="pad\.hide">Hide</);
  assert.match(pad, /window\.__TAURI__ && window\.__TAURI__\.window/);
  assert.match(pad, /current\.hide\(\)/);
  assert.doesNotMatch(pad, /window\.close\(\)/);
});

test("the pad writes the lines with a time and a speaker", () => {
  assert.match(pad, /segment\.spoken_by \|\| segment\.speaker/);
  assert.match(pad, /stamp\(segment\.at_ms\)/);
  assert.match(pad, /aria-live="polite"/);
});

test("the pad has its own window over every program", () => {
  const config = JSON.parse(conf);
  const window = config.app.windows.find((entry) => entry.label === "meeting");
  assert.ok(window, "the meeting window exists");
  assert.equal(window.alwaysOnTop, true);
  assert.equal(window.skipTaskbar, true);
  assert.equal(window.visible, false);
});

test("the app points at the pad and lets the shortcut change", () => {
  assert.match(index, /id="meeting-pad-strip"/);
  assert.match(index, /id="meeting-key"/);
  assert.match(app, /values\.meeting \|\| "Ctrl\+Alt\+Shift\+M"/);
  assert.match(index, /id="settings-meeting"/);
  assert.match(app, /saveShortcut\(\s*"meeting",/);
});
