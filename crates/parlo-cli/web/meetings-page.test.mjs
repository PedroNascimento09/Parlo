import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import test from "node:test";

const here = dirname(fileURLToPath(import.meta.url));
const index = readFileSync(join(here, "index.html"), "utf8").replace(/\r\n/g, "\n");
const app = readFileSync(join(here, "app.js"), "utf8").replace(/\r\n/g, "\n");

const pageStart = index.indexOf('id="meetings"');
const archive = index.slice(pageStart, index.indexOf('id="meeting-local"'));
const detail = index.slice(
  index.indexOf('id="meeting-detail"'),
  index.indexOf('id="meeting-detail"') + 4000,
);

test("the meetings page is an archive, not a recorder", () => {
  assert.match(archive, /<div id="meetings-main">/);
  assert.doesNotMatch(archive, /id="meeting-live"/);
  assert.doesNotMatch(archive, /id="meeting-pause"/);
  assert.doesNotMatch(archive, /data-subnav/);
  assert.doesNotMatch(archive, /id="meeting-speakers"/);
  assert.match(archive, /id="meeting-search"/);
  assert.match(archive, /id="meeting-list"/);
});

test("recording from another window stays available, folded away", () => {
  const folded = index.slice(index.indexOf('id="meeting-local"'));
  assert.match(folded, /id="meeting-live"/);
  assert.match(folded, /id="meeting-pause"/);
  assert.match(folded, /id="meeting-live-note"/);
  assert.doesNotMatch(app, /meetingSystem/);
});

test("a meeting opens as one page with its actions and a chat", () => {
  assert.match(detail, /id="meeting-detail-title"/);
  assert.match(detail, /id="meeting-detail-summary"/);
  assert.match(detail, /id="meeting-detail-lines"/);
  assert.match(detail, /id="meeting-detail-question"/);
  assert.match(detail, /id="meeting-detail-rename"/);
  assert.match(detail, /id="meeting-detail-delete"/);
  assert.match(app, /location\.hash = "#meetings\/" \+ meeting\.id/);
  assert.match(app, /function showMeetingView\(\)/);
  assert.match(app, /body: JSON\.stringify\(\{ id: meetingDetailId, question \}\)/);
});

test("the pad and the home card point at the meeting itself", () => {
  const pad = readFileSync(join(here, "meeting-pad.html"), "utf8").replace(/\r\n/g, "\n");
  assert.match(pad, /"#meetings\/" \+ encodeURIComponent\(meetingId\)/);
  assert.match(index, /id="home-meeting"/);
  assert.match(app, /homeMeeting\.href = "#meetings\/" \+ newest\.id/);
});

test("the page says where a meeting really starts", () => {
  assert.match(archive, /id="meeting-pad-note"/);
  assert.match(archive, /id="meeting-key"/);
  assert.match(app, /meetingKeyEl\.textContent = values\.meeting/);
});

test("the rare meeting tools fold away", () => {
  assert.match(index, /<details class="more section" id="meeting-import-label">/);
  assert.match(index, /<details class="more section settings-nested" id="retention">/);
});

test("reading comes before adding, and the add tools sit together", () => {
  const list = index.indexOf('id="meeting-list-section"');
  const importAt = index.indexOf('id="meeting-import-label"');
  const recordAt = index.indexOf('id="meeting-local"');
  const retentionAt = index.indexOf('id="retention"');
  assert.ok(list > 0 && importAt > list, "the transcript list comes first");
  assert.ok(recordAt > importAt, "recording from this computer follows import");
  assert.ok(retentionAt > recordAt, "retention is the last thing on the page");
});

test("the model rows hide their reference numbers", () => {
  assert.match(app, /className = "models-detail"/);
  assert.match(app, /detail\.append\(reason\)/);
  assert.match(app, /detail\.append\(quality\)/);
});
