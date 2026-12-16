import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const source = readFileSync(new URL("../src/parts/read-layout.js", import.meta.url), "utf8");

function load(state = {}) {
  const context = { state, console };
  vm.createContext(context);
  vm.runInContext(source, context);
  return context;
}

test("a new read uses the default gap and keeps the engine silence", () => {
  assert.deepEqual({ ...load().readNarration() }, { paragraph_gap_ms: 600, trim_silence: false });
});

test("the paragraph gap stays between zero and five seconds", () => {
  assert.equal(load({ readGapMs: -50 }).readNarration().paragraph_gap_ms, 0);
  assert.equal(load({ readGapMs: 12000 }).readNarration().paragraph_gap_ms, 5000);
  assert.equal(load({ readGapMs: 1250 }).readNarration().paragraph_gap_ms, 1250);
});

test("trim silence is sent only when the switch is on", () => {
  assert.equal(load({ readTrim: true }).readNarration().trim_silence, true);
  assert.equal(load({ readTrim: 0 }).readNarration().trim_silence, false);
});

test("the form shows the chosen gap and trim state", () => {
  const html = load({ readGapMs: 900, readTrim: true }).readLayoutFields();
  assert.match(html, /id="read-gap"[^>]*value="900"/);
  assert.match(html, /id="read-trim" checked/);
  const plain = load().readLayoutFields();
  assert.match(plain, /id="read-gap"[^>]*value="600"/);
  assert.doesNotMatch(plain, /id="read-trim" checked/);
});
