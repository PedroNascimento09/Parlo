const test = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { dirname, join } = require("node:path");

const { parseHash, API_TABS } = require("./routes.js");

const here = __dirname;
const read = (name) => readFileSync(join(here, name), "utf8").replace(/\r\n/g, "\n");
const index = read("index.html");
const app = read("app.js");
const api = read("api.js");
const css = read("app.css");
const routes = read("../src/serve/routes/api.rs");
const pages = read("../src/serve/routes/pages.rs");
const serve = read("../src/serve/mod.rs");

const subPages = {
  endpoints: [
    "api-endpoints-state",
    "api-endpoints-filter",
    "api-endpoints-refresh",
    "api-endpoints-list",
    "api-endpoints-note",
  ],
  tokens: [
    "api-tokens-state",
    "api-tokens-label",
    "api-tokens-create",
    "api-tokens-refresh",
    "api-tokens-secret",
    "api-tokens-list",
    "api-tokens-note",
  ],
  requests: [
    "api-requests-state",
    "api-requests-filter",
    "api-requests-refresh",
    "api-requests-clear",
    "api-requests-list",
    "api-requests-note",
  ],
  diagnostics: [
    "api-diagnostics-state",
    "api-diagnostics-refresh",
    "api-diagnostics-ping",
    "api-diagnostics-list",
    "api-diagnostics-note",
  ],
};

test("the rail carries the api section and the router knows its four sub pages", () => {
  assert.ok(index.includes('href="#api"'), "the rail has no api link");
  assert.ok(index.includes('data-route="api"'), "the api link names no route");
  assert.deepEqual(API_TABS, ["endpoints", "tokens", "requests", "diagnostics"]);
  assert.equal(parseHash("#api").canonical, "api/endpoints");
  assert.equal(parseHash("#api/tokens").canonical, "api/tokens");
  assert.equal(parseHash("#api/requests").canonical, "api/requests");
  assert.equal(parseHash("#api/diagnostics").canonical, "api/diagnostics");
  assert.equal(parseHash("#api/nonsense").canonical, "api/endpoints");
});

test("the sub menu lists the four pages and the rail files them under adjust", () => {
  const start = app.indexOf("const NAV_TREE = {");
  const tree = app.slice(start, app.indexOf("  activity: [", start));
  for (const tab of API_TABS) {
    assert.ok(tree.includes(`api/${tab}`), `${tab} has no sub menu entry`);
  }
  assert.ok(app.includes('api: ["nav.api", "API"]'), "the section has no title");
  assert.ok(
    app.includes('["adjust", "Adjust", ["api", "settings"]]'),
    "api is filed outside adjust",
  );
});

test("every sub page is a section with the controls it claims", () => {
  for (const [tab, ids] of Object.entries(subPages)) {
    const start = index.indexOf(`id="api-${tab}"`);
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
    app.includes('api: ["api", "api-endpoints", "api-tokens", "api-requests", "api-diagnostics"]'),
  );
  assert.ok(app.includes("function showApiTab"));
  assert.ok(app.includes("showApiTab(apiTab)"));
  assert.ok(app.includes("apiTab = parsed.apiTab"));
});

test("every api control is read by the script that makes it work", () => {
  for (const ids of Object.values(subPages)) {
    for (const id of ids) {
      assert.ok(api.includes(`"${id}"`), `${id} is never read by api.js`);
    }
  }
  for (const call of [
    'apiRequest("/api/endpoints")',
    'apiRequest("/api/tokens")',
    'apiRequest("/api/tokens", {',
    'apiRequest("/api/tokens/revoke"',
    'apiRequest("/api/requests")',
    'apiRequest("/api/requests/clear"',
    'apiRequest("/api/diagnostics")',
    'apiRequest("/api/ping"',
  ]) {
    assert.ok(api.includes(call), `api.js never calls ${call}`);
  }
  assert.ok(api.includes('Authorization: "Bearer "'), "the pages forget the token");
});

test("the routes the api pages call are the routes the server answers", () => {
  for (const path of [
    "/api/endpoints",
    "/api/tokens",
    "/api/tokens/revoke",
    "/api/requests",
    "/api/requests/clear",
    "/api/diagnostics",
    "/api/ping",
  ]) {
    assert.ok(routes.includes(`"${path}"`), `the server has no ${path}`);
    assert.ok(api.includes(`"${path}`), `api.js does not call ${path}`);
  }
  assert.ok(
    routes.includes("inventory::ROUTES"),
    "the endpoint list is not read from the route table",
  );
});

test("the api script is served by the app it is written for", () => {
  assert.ok(index.includes('<script src="/api.js"></script>'));
  assert.ok(serve.includes('include_str!("../../web/api.js")'));
  assert.ok(pages.includes('"/api.js"'), "the router does not serve api.js");
  assert.ok(pages.includes("text/javascript"));
});

test("each state has a style and the section only asks when it is open", () => {
  for (const selector of [".api-root", ".api-secret", ".api-facts", ".api-fact dd"]) {
    assert.ok(css.includes(selector), `${selector} has no style`);
  }
  assert.ok(api.includes("onApiRoute()"), "the pages ask the server on every route");
  assert.ok(api.includes("stopApiTicker()"), "the request log is watched after the section closes");
  assert.ok(api.includes("No endpoint matches "), "a filtered-out list says nothing");
  assert.ok(api.includes("Create one for a script"), "the empty token list says nothing");
  assert.ok(api.includes("Could not read the endpoints: "), "a failure is not named");
  assert.ok(api.includes("is-armed"), "clear has no second click");
  assert.ok(api.includes("dataset.tone"), "the state line has no tone the styles can paint");
  assert.ok(
    api.includes("ParloRoutes.parseHash(location.hash).apiTab"),
    "the section does not load itself when it is opened by a link",
  );
});
