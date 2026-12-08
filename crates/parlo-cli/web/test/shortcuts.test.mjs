import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const parts = join(here, "..", "src", "parts");
const sheet = readFileSync(join(parts, "shortcuts.js"), "utf8");
const rows = Array.from(
  sheet.matchAll(/\{ keys: \[([^\]]+)\], label: "([^"]+)", where: "([^"]+)", source: "([^"]+)" \}/g),
  (hit) => ({
    keys: hit[1].split(",").map((key) => key.trim().replace(/"/g, "")),
    label: hit[2],
    where: hit[3],
    source: hit[4]
  })
);

const modifier = { Ctrl: /ctrlKey|metaKey/, Alt: /altKey/, Shift: /shiftKey/ };

test("the sheet lists every global key it claims", () => {
  assert.ok(rows.length >= 8, "the sheet lost rows");
  const seen = new Set();
  rows.forEach((row) => {
    const id = row.where + ":" + row.keys.join("+");
    assert.ok(!seen.has(id), "two rows claim the same key: " + id);
    seen.add(id);
  });
});

test("every listed key is still handled in its source part", () => {
  rows.forEach((row) => {
    const file = readFileSync(join(parts, row.source + ".js"), "utf8");
    row.keys.forEach((key) => {
      if (modifier[key]) {
        assert.match(file, modifier[key], row.label + " claims " + key + " but " + row.source + " never reads it");
        return;
      }
      const literal = key === "Esc" ? '"escape"' : '"' + key.toLowerCase() + '"';
      assert.ok(file.toLowerCase().includes(literal), row.label + " claims " + key + " but " + row.source + " has no " + literal);
    });
  });
});
