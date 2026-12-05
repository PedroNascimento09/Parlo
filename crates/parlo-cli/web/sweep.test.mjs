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
const css = readFileSync(join(here, "app.css"), "utf8").replace(/\r\n/g, "\n");
const routes = require("./routes.js");

const SECTION_IDS = { "voice-studio": "voice", "voice-library": "voices" };
const SECTIONED_ROUTES = routes.ROUTES.filter((route) => route !== "home");

test("every route and settings leaf has a section of its own", () => {
  for (const route of SECTIONED_ROUTES) {
    const id = SECTION_IDS[route] || route;
    assert.ok(index.includes(`id="${id}"`), `#${route} has no section`);
  }
  for (const [tab, leaves] of Object.entries(routes.SETTINGS_LEAVES)) {
    const named = Array.isArray(leaves)
      ? leaves.map((leaf) => [leaf, []])
      : Object.entries(leaves);
    for (const [leaf, ids] of named) {
      assert.equal(routes.parseHash(`#settings/${tab}/${leaf}`).settingsLeaf, leaf);
      for (const id of ids) {
        assert.ok(index.includes(`id="${id}"`), `#settings/${tab}/${leaf} has no #${id}`);
      }
    }
  }
});

test("the tab order follows the document", () => {
  assert.equal((index.match(/tabindex="[1-9]/g) || []).length, 0);
  assert.ok((css.match(/:focus-visible/g) || []).length >= 10);
  assert.match(index, /<main id="main" tabindex="-1">/);
  assert.match(app, /Escape/);
});

test("every static button has a name a screen reader can read", () => {
  const buttons = [...index.matchAll(/<button\b([^>]*)>([\s\S]*?)<\/button>/g)];
  assert.ok(buttons.length > 0);
  for (const [, attributes, body] of buttons) {
    const text = body.replace(/<[^>]+>/g, "").replace(/&[a-z]+;/g, "").trim();
    const label = (attributes.match(/aria-label="([^"]+)"/) || [])[1];
    assert.ok(text || label, `an unnamed button: ${attributes.trim()}`);
  }
});

function blocks(selector) {
  const found = [];
  let from = 0;
  while (from < css.length) {
    const at = css.indexOf(selector, from);
    if (at < 0) break;
    const open = css.indexOf("{", at);
    const close = css.indexOf("}", open);
    if (open < 0 || close < 0) break;
    found.push(css.slice(open + 1, close));
    from = close + 1;
  }
  return found;
}

function variables(text) {
  return Object.fromEntries(
    [...text.matchAll(/--([a-z-]+):\s*(#[0-9a-fA-F]{6})\s*;/g)].map(([, name, value]) => [
      name,
      value.toLowerCase(),
    ]),
  );
}

function luminance(hex) {
  const channels = [1, 3, 5]
    .map((at) => parseInt(hex.slice(at, at + 2), 16) / 255)
    .map((value) => (value <= 0.03928 ? value / 12.92 : Math.pow((value + 0.055) / 1.055, 2.4)));
  return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
}

function ratio(one, other) {
  const [light, dark] = [luminance(one), luminance(other)].sort((a, b) => b - a);
  return (light + 0.05) / (dark + 0.05);
}

test("text and controls reach the contrast floor in both themes", () => {
  const light = Object.assign(
    {},
    ...blocks(":root {").map(variables),
    ...blocks(':root[data-theme="light"] {').map(variables),
  );
  const dark = {
    ...light,
    ...Object.assign({}, ...blocks(':root[data-theme="dark"] {').map(variables)),
  };
  for (const [theme, tokens] of Object.entries({ light, dark })) {
    assert.ok(tokens.ink && tokens.canvas && tokens.surface && tokens.muted, theme);
    assert.ok(ratio(tokens.ink, tokens.canvas) >= 7, `${theme} ink on canvas`);
    assert.ok(ratio(tokens.ink, tokens.surface) >= 7, `${theme} ink on surface`);
    assert.ok(ratio(tokens.muted, tokens.canvas) >= 4.5, `${theme} muted on canvas`);
    assert.ok(ratio(tokens.muted, tokens.surface) >= 4.5, `${theme} muted on surface`);
    assert.ok(ratio(tokens["accent-ink"], tokens.accent) >= 4.5, `${theme} accent text`);
  }
});
