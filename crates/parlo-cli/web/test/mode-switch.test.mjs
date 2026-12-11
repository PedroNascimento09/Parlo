import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const source = readFileSync(new URL("../src/parts/mode-switch.js", import.meta.url), "utf8");

function load(packs, units, from) {
  const context = {
    chosenMode: () => from,
    modePacksOf: (list) => list,
    api: async (path) => (path === "/models/packs" ? { packs } : { models: units }),
    fmtBytes: (bytes) => bytes + " B",
    toast: () => {},
    setInterval: () => 0,
    clearInterval: () => {},
    window: { confirm: () => false },
    console,
  };
  vm.createContext(context);
  vm.runInContext(source, context);
  return context;
}

test("a model both modes use is never offered for removal", async () => {
  const packs = [
    { id: "light", models: ["voice-a", "voice-b"] },
    { id: "rich", models: ["voice-b", "voice-c"] },
  ];
  const units = [
    { id: "voice-a", name: "A", installed: true },
    { id: "voice-b", name: "B", installed: true },
  ];
  const stale = await load(packs, units, "light").staleUnitsFor("rich");
  assert.deepEqual(
    Array.from(stale, (unit) => unit.id),
    ["voice-a"]
  );
});

test("a model the new mode keeps is not asked about", async () => {
  const packs = [
    { id: "light", models: ["voice-a"] },
    { id: "rich", models: ["voice-a"] },
  ];
  const units = [{ id: "voice-a", name: "A", installed: true }];
  assert.equal((await load(packs, units, "light").staleUnitsFor("rich")).length, 0);
});

test("a model that is not installed is not asked about", async () => {
  const packs = [
    { id: "light", models: ["voice-a"] },
    { id: "rich", models: [] },
  ];
  const units = [{ id: "voice-a", name: "A", installed: false }];
  assert.equal((await load(packs, units, "light").staleUnitsFor("rich")).length, 0);
});

test("nothing is asked when no mode was chosen before", async () => {
  const packs = [{ id: "light", models: ["voice-a"] }];
  const units = [{ id: "voice-a", name: "A", installed: true }];
  assert.equal((await load(packs, units, "").staleUnitsFor("light")).length, 0);
});

test("choosing the mode already in use asks nothing", async () => {
  const packs = [{ id: "light", models: ["voice-a"] }];
  const units = [{ id: "voice-a", name: "A", installed: true }];
  assert.equal((await load(packs, units, "light").staleUnitsFor("light")).length, 0);
});
