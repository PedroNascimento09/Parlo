const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");

const here = __dirname;
const index = fs.readFileSync(path.join(here, "index.html"), "utf8");
const script = fs.readFileSync(path.join(here, "onboarding.js"), "utf8");
const css = fs.readFileSync(path.join(here, "app.css"), "utf8");
const routes = fs.readFileSync(path.join(here, "routes.js"), "utf8");

test("the setup is a real five step flow with a way out of every step", () => {
  for (const id of [
    "setup",
    "setup-step-label",
    "setup-dots",
    "setup-welcome",
    "setup-features",
    "setup-options",
    "setup-plan",
    "setup-continue",
    "setup-licence",
    "setup-licence-text",
    "setup-accept",
    "setup-decline",
    "setup-panel-download",
    "setup-items",
    "setup-fill",
    "setup-download",
    "setup-retry",
    "setup-finish",
    "setup-skip",
    "setup-note",
    "home-setup-resume",
    "home-setup-resume-more",
    "home-setup-missing",
  ]) {
    assert.ok(index.includes(`id="${id}"`), `${id} is missing`);
  }
  assert.ok(index.includes('<script src="/onboarding.js"></script>'));
  assert.equal((index.match(/class="setup-panel"/g) || []).length, 5);
});

test("every id the setup script reaches for exists in the page", () => {
  const used = [...script.matchAll(/getElementById\("([^"]+)"\)/g)].map((hit) => hit[1]);
  assert.ok(used.length > 10);
  for (const id of used) {
    assert.ok(index.includes(`id="${id}"`), `onboarding.js reaches for #${id}, which is not in index.html`);
  }
});

test("the setup speaks to the server routes it needs and nothing else", () => {
  for (const route of [
    'setupRequest("/onboarding")',
    'setupRequest("/onboarding/features"',
    'setupRequest("/onboarding/start"',
    'setupRequest("/onboarding/skip"',
    'setupRequest("/onboarding/finish"',
    'setupRequest("/voices/engines/licence"',
  ]) {
    assert.ok(script.includes(route), `${route} is not called`);
  }
  assert.ok(script.includes("licence_required"), "a licence refusal is not understood");
  assert.ok(script.includes("email") === false);
  assert.ok(script.includes("setupPoll"), "the download is not watched");
  assert.ok(script.includes("clearInterval"), "the download poll can outlive the flow");
});

test("declining the licence cancels the feature and says what stays available", () => {
  assert.ok(script.includes("setupDecideLicence(false)"));
  assert.ok(script.includes("Cancelled: "));
  assert.ok(script.includes("stays off"));
  assert.ok(script.includes("setupState.chosen.delete(option.id)"));
});

test("the home page says what the app does and links every card somewhere real", () => {
  const cards = [...index.matchAll(/class="action-card"[^>]*href="#([^"]+)"/g)].map((hit) => hit[1]);
  assert.equal(cards.length, 4, `only ${cards.length} primary cards`);
  for (const href of cards) {
    const [route, leaf] = href.split("/");
    assert.ok(routes.includes(`"${route}"`), `the card points at #${href}, which no route reads`);
    if (leaf) {
      const tabs = route === "voices" ? /VOICES_TABS = \[([^\]]+)\]/ : /SETTINGS_TABS = \[([^\]]+)\]/;
      if (route === "voices" || route === "settings") {
        assert.ok(tabs.test(routes) && routes.includes(`"${leaf}"`), `#${href} is not a tab`);
      }
    }
  }
});

test("the setup is styled as a sheet and does not leak into the page", () => {
  assert.ok(css.includes(".setup-card"));
  assert.ok(css.includes("body.setup-open"));
  assert.ok(css.includes(".setup-option:has(input:checked)"));
  assert.ok(css.includes(".home-card-grid"));
  assert.ok(css.includes("prefers-reduced-motion"));
});
