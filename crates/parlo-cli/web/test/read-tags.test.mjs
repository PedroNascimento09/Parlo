import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const source = readFileSync(new URL("../src/parts/read-tags.js", import.meta.url), "utf8");

function load() {
  const context = { state: {}, esc: (text) => String(text), console };
  vm.createContext(context);
  vm.runInContext(source, context);
  return context;
}

test("an empty query lists every tag in the menu", () => {
  const api = load();
  assert.equal(api.tagMenuMatches("").length, api.READ_TAG_CHOICES.length);
  assert.ok(api.tagMenuMatches("").length > 30);
});

test("a prefix narrows the tags by the start of the name", () => {
  const tags = Array.from(load().tagMenuMatches("pa"), (choice) => choice.tag);
  assert.deepEqual(tags, ["[pause]", "[pause 500ms]", "[pause 1s]"]);
});

test("the match ignores case", () => {
  const tags = Array.from(load().tagMenuMatches("SL"), (choice) => choice.tag);
  assert.deepEqual(tags, ["[slow]", "[slow]"]);
});

test("a query that matches no tag returns nothing instead of every tag", () => {
  assert.equal(load().tagMenuMatches("zzz").length, 0);
});

test("a closing tag keeps its tail for the menu", () => {
  const choice = Array.from(load().tagMenuMatches("slow")).find((item) => item.tail);
  assert.equal(choice.tag, "[slow]");
  assert.equal(choice.tail, "[/slow]");
});
