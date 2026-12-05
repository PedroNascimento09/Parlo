const test = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { dirname, join } = require("node:path");

const { parseHash, ACTIVITY_TABS } = require("./routes.js");

const here = __dirname;
const read = (name) => readFileSync(join(here, name), "utf8").replace(/\r\n/g, "\n");
const index = read("index.html");
const app = read("app.js");
const activity = read("activity.js");
const css = read("app.css");
const routes = read("../src/serve/routes/activity.rs");
const pages = read("../src/serve/routes/pages.rs");
const serve = read("../src/serve/mod.rs");

const subPages = {
  downloads: [
    "activity-downloads-state",
    "activity-downloads-refresh",
    "activity-downloads-start",
    "activity-downloads-cancel",
    "activity-downloads-meter",
    "activity-downloads-list",
    "activity-downloads-note",
  ],
  jobs: [
    "activity-jobs-state",
    "activity-jobs-refresh",
    "activity-jobs-list",
    "activity-jobs-note",
  ],
  sessions: [
    "activity-sessions-state",
    "activity-sessions-refresh",
    "activity-sessions-clear",
    "activity-sessions-list",
    "activity-sessions-detail",
    "activity-sessions-note",
  ],
  errors: [
    "activity-errors-state",
    "activity-errors-refresh",
    "activity-errors-clear",
    "activity-errors-list",
    "activity-errors-note",
  ],
};

test("the rail carries the activity section and the router knows its four sub pages", () => {
  assert.ok(index.includes('href="#activity"'), "the rail has no activity link");
  assert.ok(index.includes('data-route="activity"'), "the activity link names no route");
  assert.deepEqual(ACTIVITY_TABS, ["downloads", "jobs", "sessions", "errors"]);
  assert.equal(parseHash("#activity").canonical, "activity/downloads");
  assert.equal(parseHash("#activity/jobs").canonical, "activity/jobs");
  assert.equal(parseHash("#activity/sessions").canonical, "activity/sessions");
  assert.equal(parseHash("#activity/errors").canonical, "activity/errors");
  assert.equal(parseHash("#activity/nonsense").canonical, "activity/downloads");
});

test("the sub menu lists the four pages and the rail files them under review", () => {
  const start = app.indexOf("const NAV_TREE = {");
  const tree = app.slice(start, app.indexOf("  library: [", start));
  for (const tab of ACTIVITY_TABS) {
    assert.ok(tree.includes(`activity/${tab}`), `${tab} has no sub menu entry`);
  }
  assert.ok(app.includes('activity: ["nav.activity", "Activity"]'), "the section has no title");
  assert.ok(
    app.includes('["organize", "Organize", ["meetings", "library", "activity"]]'),
    "activity is filed outside organize",
  );
});

test("every sub page is a section with the controls it claims", () => {
  for (const [tab, ids] of Object.entries(subPages)) {
    const start = index.indexOf(`id="activity-${tab}"`);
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
      'activity: [\n    "activity",\n    "activity-downloads",\n    "activity-jobs",\n    "activity-sessions",\n    "activity-errors",\n  ]',
    ),
  );
  assert.ok(app.includes("function showActivityTab"));
  assert.ok(app.includes("showActivityTab(activityTab)"));
  assert.ok(app.includes("activityTab = parsed.activityTab"));
});

test("every activity control is read by the script that makes it work", () => {
  for (const ids of Object.values(subPages)) {
    for (const id of ids) {
      assert.ok(activity.includes(`"${id}"`), `${id} is never read by activity.js`);
    }
  }
  for (const call of [
    'activityRequest("/activity/downloads")',
    'activityRequest("/activity/downloads/start"',
    'activityRequest("/activity/downloads/cancel"',
    'activityRequest("/activity/jobs")',
    'activityRequest("/activity/jobs/cancel"',
    'activityRequest("/activity/sessions")',
    'activityRequest("/activity/sessions/clear"',
    'activityRequest("/activity/errors")',
    'activityRequest("/activity/errors/clear"',
  ]) {
    assert.ok(activity.includes(call), `activity.js never calls ${call}`);
  }
  assert.ok(activity.includes('Authorization: "Bearer "'), "the pages forget the token");
});

test("the routes the activity pages call are the routes the server answers", () => {
  for (const path of [
    "/activity/downloads",
    "/activity/downloads/start",
    "/activity/downloads/cancel",
    "/activity/jobs",
    "/activity/jobs/cancel",
    "/activity/sessions",
    "/activity/sessions/open",
    "/activity/sessions/clear",
    "/activity/errors",
    "/activity/errors/clear",
  ]) {
    assert.ok(routes.includes(`"${path}"`), `the server has no ${path}`);
    if (path !== "/activity/sessions/open") {
      assert.ok(activity.includes(`"${path}`), `activity.js does not call ${path}`);
    }
  }
});

test("the activity script is served by the app it is written for", () => {
  assert.ok(index.includes('<script src="/activity.js"></script>'));
  assert.ok(serve.includes('include_str!("../../web/activity.js")'));
  assert.ok(pages.includes('"/activity.js"'), "the router does not serve activity.js");
  assert.ok(pages.includes("text/javascript"));
});

test("each state has a style and the section only asks when it is open", () => {
  for (const selector of [
    '.activity-state[data-tone="busy"]',
    '.activity-state[data-tone="error"]',
    '.activity-item[data-state="failed"]',
    '.activity-meter',
  ]) {
    assert.ok(css.includes(selector), `${selector} has no style`);
  }
  assert.ok(activity.includes("onActivityRoute()"), "the pages ask the server on every route");
  assert.ok(activity.includes("stopTicker()"), "the queue is watched after the section closes");
  assert.ok(activity.includes("No job has run on this machine yet."), "the empty queue is silent");
  assert.ok(activity.includes("Nothing crashed since this log was last cleared."));
  assert.ok(activity.includes("Could not read the downloads: "), "a failure is not named");
  assert.ok(activity.includes("is-armed"), "clear has no second click");
  assert.ok(activity.includes("dataset.tone"), "the state line has no tone the styles can paint");
  assert.ok(
    activity.includes("ParloRoutes.parseHash(location.hash).activityTab"),
    "the section does not load itself when it is opened by a link",
  );
});
