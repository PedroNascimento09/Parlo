import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const css = readFileSync(new URL("../src/styles/tokens.css", import.meta.url), "utf8");

function block(selector) {
  const start = css.indexOf(selector);
  assert.notEqual(start, -1, `tokens.css has ${selector}`);
  const open = css.indexOf("{", start);
  let depth = 0;
  for (let at = open; at < css.length; at += 1) {
    if (css[at] === "{") depth += 1;
    if (css[at] === "}") {
      depth -= 1;
      if (depth === 0) return css.slice(open + 1, at);
    }
  }
  throw new Error(`${selector} is not closed`);
}

function colour(text, name) {
  const match = text.match(new RegExp(`--${name}:\\s*(#[0-9a-fA-F]{6})`));
  assert.ok(match, `--${name} is a plain colour`);
  return match[1];
}

function luminance(hex) {
  const channels = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16) / 255);
  const linear = channels.map((value) => (value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4));
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
}

function ratio(one, other) {
  const [light, dark] = [luminance(one), luminance(other)].sort((a, b) => b - a);
  return (light + 0.05) / (dark + 0.05);
}

for (const [theme, selector] of [
  ["light", ":root"],
  ["dark", '[data-theme="dark"]'],
]) {
  test(`every text colour is readable in the ${theme} theme`, () => {
    const tokens = block(selector);
    const background = colour(tokens, "bg");
    for (const name of ["ink", "ink-2", "ink-3", "accent", "danger"]) {
      const measured = ratio(colour(tokens, name), background);
      assert.ok(measured >= 4.5, `--${name} on --bg is ${measured.toFixed(2)}:1, under 4.5:1`);
    }
    const primary = ratio(colour(tokens, "ink"), background);
    assert.ok(primary >= 7, `--ink on --bg is ${primary.toFixed(2)}:1, under 7:1`);
  });
}
