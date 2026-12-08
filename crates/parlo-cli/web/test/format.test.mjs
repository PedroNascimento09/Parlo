import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { jsParts, windowParts } from "../src/order.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const parts = join(here, "..", "src", "parts");
const source = ["format", "format-2"]
  .map((name) => readFileSync(join(parts, name + ".js"), "utf8"))
  .join("\n");
const helpers = new Function(source + "\nreturn { esc, fmtBytes, fmtDuration, fmtWhen, words, dayOf };")();

test("esc keeps text and escapes markup", () => {
  assert.equal(helpers.esc("Parlo"), "Parlo");
  assert.equal(helpers.esc(null), "");
  assert.equal(helpers.esc("<b>a & b</b>"), "&lt;b&gt;a &amp; b&lt;/b&gt;");
  assert.equal(helpers.esc('say "this"'), "say &quot;this&quot;");
});

test("bytes are readable at every size", () => {
  assert.match(helpers.fmtBytes(0), /0/);
  assert.match(helpers.fmtBytes(1024 * 1024), /MB/);
  assert.match(helpers.fmtBytes(3 * 1024 * 1024 * 1024), /GB/);
});

test("durations keep the minutes and the seconds", () => {
  assert.equal(helpers.fmtDuration(65), "1:05");
  assert.equal(helpers.fmtDuration(9), "0:09");
  assert.equal(helpers.fmtDuration(3600), "1:00:00");
});

test("words counts what was written", () => {
  assert.equal(helpers.words(""), 0);
  assert.equal(helpers.words("one two three"), 3);
});

test("a day starts at midnight local time", () => {
  const date = new Date(2026, 4, 12, 15, 30);
  assert.equal(helpers.dayOf(date), new Date(2026, 4, 12).getTime());
});

test("every part is in one of the bundles", () => {
  const listed = new Set([...jsParts, ...windowParts]);
  const files = readdirSync(parts)
    .filter((name) => name.endsWith(".js"))
    .map((name) => name.replace(/\.js$/, ""));
  const missing = files.filter((name) => !listed.has(name));
  assert.deepEqual(missing, [], "parts missing from src/order.mjs: " + missing.join(", "));
});
