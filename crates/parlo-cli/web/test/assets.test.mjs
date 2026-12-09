import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const web = join(here, "..");
const parts = join(web, "src", "parts");
const index = readFileSync(join(web, "src", "index.html"), "utf8");
const identity = readFileSync(join(web, "src", "styles", "identity.css"), "utf8");

const symbols = new Set(Array.from(index.matchAll(/id="([iv]-[a-z-]+)"/g), (hit) => hit[1]));
const sources = readdirSync(parts)
  .filter((name) => name.endsWith(".js"))
  .map((name) => readFileSync(join(parts, name), "utf8"))
  .join("\n");

test("every icon a screen asks for exists in the sprite", () => {
  const used = new Set(Array.from(sources.matchAll(/#(i-[a-z-]+)/g), (hit) => hit[1]));
  const missing = [...used].filter((name) => !symbols.has(name));
  assert.deepEqual(missing, [], "icons used but not defined: " + missing.join(", "));
});

test("the six voice glyphs are in the sprite", () => {
  const glyphs = ["v-dot", "v-bars", "v-wave", "v-arc", "v-square", "v-slash"];
  for (const glyph of glyphs) assert.ok(symbols.has(glyph), glyph + " is missing");
});

test("the glyph colours used by voice marks exist", () => {
  const colours = { 0: "clay", 1: "moss", 2: "indigo", 3: "plum", 4: "teal", 5: "slate" };
  for (const [index, name] of Object.entries(colours)) {
    assert.match(identity, new RegExp("\\.orb-c" + index + "\\s*\\{[^}]*--orb-color: var\\(--" + name + "\\)"));
  }
});

test("the mark is a P drawn in two strokes", () => {
  const mark = readFileSync(join(web, "..", "..", "..", "assets", "parlo-mark.svg"), "utf8");
  const strokes = Array.from(mark.matchAll(/<path d="M[^"]+" stroke="(#[0-9a-f]{6})"/g), (hit) => hit[1]);
  assert.equal(strokes.length, 2, "the mark has a stem and a bowl");
  assert.notEqual(strokes[0], strokes[1], "the two strokes differ in colour");
  assert.ok(!mark.includes("<rect x="), "the waveform bars are gone");
  assert.ok(!index.includes('id="i-mark"'), "the four-square mark is gone from the sprite");
});
